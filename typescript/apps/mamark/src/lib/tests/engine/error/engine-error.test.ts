import { expect, test } from 'bun:test';
import { describeFailure } from '../../../engine/error/describe-failure';
import { engineError } from '../../../engine/error/engine-error';
import { engineFailure } from '../../../engine/error/engine-failure';
import { EngineFaultError } from '../../../engine/error/engine-fault-error';
import { EngineRefusalError } from '../../../engine/error/engine-refusal-error';
import { ERROR_CODES, type ErrorName } from '../../../engine/error/error-codes';
import { french } from '../../../text/french';

const reported = (code: number, name: string) => ({ code, name, message: 'english detail of the engine' });

test('every cause has a French text of its own', () => {
  const names = Object.keys(ERROR_CODES) as ErrorName[];
  const texts = names.map(name => describeFailure(engineError(reported(ERROR_CODES[name], name))));
  for (const text of texts) {
    expect(text).not.toContain('english detail');
    expect(text.trim().length).toBeGreaterThan(0);
  }
  expect(new Set(texts).size).toBe(names.length);
});

test('a cause is told by its number, and an unknown one still says which and what', () => {
  expect(describeFailure(engineError(reported(ERROR_CODES.DamagedImage, 'renamed'))))
    .toBe(french.failures.engine.DamagedImage);
  expect(describeFailure(engineError(reported(999, 'AddedLater'))))
    .toBe('Le traitement a échoué (erreur 999 : english detail of the engine).');
});

test('a rejection without a cause number is a fault that keeps what it reports', () => {
  const rejections = ['command not found', new TypeError('no module'), new DOMException('detached', 'DataCloneError')];
  for (const rejection of rejections) {
    expect(engineFailure(rejection)).toBeUndefined();
    const failure = engineError(rejection);
    expect(failure).toBeInstanceOf(EngineFaultError);
    expect(failure).not.toBeInstanceOf(EngineRefusalError);
    expect(describeFailure(failure)).toContain(String(rejection));
  }
});
