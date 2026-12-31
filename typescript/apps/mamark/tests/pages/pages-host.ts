import { join } from 'node:path';

/** The path GitHub Pages serves the project site of this repository under. */
export const PROJECT_PATH = '/mamark/';

/** The cache lifetime GitHub Pages declares for the files of a site. */
export const PAGES_CACHE_CONTROL = 'max-age=600';

const INDEX_FILE = 'index.html';
const MOVED_PERMANENTLY = 301;
const NOT_FOUND = 404;

/** A request the host answered. */
export interface AnsweredRequest {
  readonly path: string;
  readonly status: number;
}

/** A local stand-in for GitHub Pages and one project site. */
export interface PagesHost {
  /** Address of the site, with its final slash. */
  readonly url: string;
  /** Every request answered so far, those of the service worker included. */
  readonly requests: readonly AnsweredRequest[];
  /** Closes the server and its connections, after which nothing answers at its address. */
  stop(): Promise<void>;
}

/**
 * Serves the files of one folder below {@link PROJECT_PATH}, as GitHub Pages serves a project site.
 *
 * @remarks
 * The address without its final slash moves to the address with it.
 * Every other address the folder does not hold is not found.
 * The folder is read at each request, so a change of its files is a new publication.
 */
export function servePagesSite(folder: string, cacheControl = PAGES_CACHE_CONTROL): PagesHost {
  const requests: AnsweredRequest[] = [];
  const answer = async (path: string): Promise<Response> => {
    if (path === PROJECT_PATH.slice(0, -1)) {
      return new Response(null, { status: MOVED_PERMANENTLY, headers: { Location: PROJECT_PATH } });
    }
    if (path.startsWith(PROJECT_PATH)) {
      const file = Bun.file(join(folder, path.slice(PROJECT_PATH.length) || INDEX_FILE));
      if (await file.exists()) return new Response(file, { headers: { 'Cache-Control': cacheControl } });
    }
    return new Response('Not found', { status: NOT_FOUND });
  };
  const server = Bun.serve({
    hostname: '127.0.0.1',
    port: 0,
    async fetch(request) {
      const path = new URL(request.url).pathname;
      const response = await answer(path);
      requests.push({ path, status: response.status });
      return response;
    },
  });
  return {
    url: new URL(PROJECT_PATH, server.url).href,
    requests,
    stop: () => server.stop(true),
  };
}
