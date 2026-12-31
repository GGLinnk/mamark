import { expect, test } from 'bun:test';
import { PreviewController } from '../../preview/preview-controller';

const tick = () => Bun.sleep(5);

test('a late preview cannot overwrite newer settings and renders never overlap', async () => {
  const rendered: number[] = [];
  const errors: unknown[] = [];
  const first = Promise.withResolvers<number>();
  let active = 0;
  const controller = new PreviewController<number>(value => rendered.push(value), error => errors.push(error), 0);
  controller.request(async () => { active++; await first.promise; active--; return 1; });
  await tick();
  controller.request(async () => { expect(active).toBe(0); return 2; });
  await tick();
  first.resolve(1);
  await controller.idle();
  expect(rendered).toEqual([2]);
  expect(errors).toEqual([]);
  controller.dispose();
});

test('rapid changes are coalesced and cancelled work cannot publish', async () => {
  const rendered: number[] = [];
  const controller = new PreviewController<number>(value => rendered.push(value), () => {}, 0);
  controller.request(async () => 1);
  controller.request(async () => 2);
  controller.request(async () => 3);
  await tick();
  await controller.idle();
  expect(rendered).toEqual([3]);
  const late = Promise.withResolvers<number>();
  controller.request(() => late.promise);
  await tick();
  controller.cancel();
  late.resolve(4);
  await controller.idle();
  expect(rendered).toEqual([3]);
  controller.dispose();
});

test('current failures are reported, disposed results are ignored', async () => {
  const errors: unknown[] = [];
  const controller = new PreviewController<number>(
    () => { throw new Error('unexpected'); }, value => errors.push(value), 0);
  controller.request(async () => { throw new Error('synthetic render failure'); });
  await tick();
  await controller.idle();
  expect(errors).toHaveLength(1);
  const late = Promise.withResolvers<number>();
  controller.request(() => late.promise);
  await tick();
  controller.dispose();
  late.resolve(2);
  await controller.idle();
  expect(errors).toHaveLength(1);
});

test('continuous input does not restart the render deadline', async () => {
  const rendered: number[] = [];
  const controller = new PreviewController<number>(value => rendered.push(value), () => {}, 8, true);
  for (let index = 0; index < 20; index++) {
    controller.request(async () => index);
    await Bun.sleep(2);
  }
  // A render starts while the input is still going on.
  expect(rendered.length).toBeGreaterThan(0);
  await controller.idle();
  expect(rendered.at(-1)).toBe(19);
  controller.dispose();
});

test('interactive frames can publish while newer settings wait, but not across cancellation', async () => {
  const frames: [number, boolean][] = [];
  const first = Promise.withResolvers<number>();
  const controller = new PreviewController<number>(
    (value, current) => frames.push([value, current]), () => {}, 0, true);
  controller.request(() => first.promise);
  await tick();
  controller.request(async () => 2);
  first.resolve(1);
  await controller.idle();
  expect(frames).toEqual([[1, false], [2, true]]);
  const stale = Promise.withResolvers<number>();
  controller.request(() => stale.promise);
  await tick();
  controller.cancel();
  controller.request(async () => 4);
  stale.resolve(3);
  await controller.idle();
  expect(frames).toEqual([[1, false], [2, true], [4, true]]);
  controller.dispose();
});

test('pending callbacks are drained by idle and disposed controllers stay closed', async () => {
  const rendered: number[] = [];
  const controller = new PreviewController<number>(value => rendered.push(value), () => {}, 100);
  controller.request(async () => 5);
  await controller.idle();
  expect(rendered).toEqual([5]);
  controller.dispose();
  controller.request(async () => 6);
  await controller.idle();
  expect(rendered).toEqual([5]);
});
