/** Base path prefix for raw asset URLs (public/ files bypass basePath). */
export const BASE =
  process.env.NODE_ENV === 'production' ? '/open.csv' : '';
