import http from 'k6/http';
import { check, sleep } from 'k6';

const BASE_URL = __ENV.BASE_URL || 'http://127.0.0.1:8080';
const SLEEP_SECONDS = Number(__ENV.SLEEP_SECONDS ?? '0.2');

export const options = {
  vus: Number(__ENV.VUS || '10'),
  duration: __ENV.DURATION || '30s',
  thresholds: {
    http_req_failed: ['rate<0.01'],
    http_req_duration: ['p(95)<500'],
  },
};

const endpoints = [
  { name: 'health', path: '/ptn/health' },
  { name: 'ptn_list', path: '/ptn' },
  { name: 'prodi_search', path: '/ptn/prodi?nama=kedokteran' },
  { name: 'prodi_list_ui', path: '/ptn/1/prodi' },
  { name: 'prodi_list_unesa', path: '/ptn/115/prodi' },
  { name: 'prodi_detail_unesa', path: '/ptn/115/prodi/2476' },
];

export default function () {
  for (const endpoint of endpoints) {
    const res = http.get(`${BASE_URL}${endpoint.path}`, {
      tags: { endpoint: endpoint.name },
    });
    check(res, {
      'status 200': (r) => r.status === 200,
    });
  }

  const snbpBody = JSON.stringify({ jalur: 'snbp', rata_rata_rapor: 82.5 });
  const snbpRes = http.post(
    `${BASE_URL}/ptn/1/prodi/221/bandingkan`,
    snbpBody,
    {
      headers: { 'Content-Type': 'application/json' },
      tags: { endpoint: 'bandingkan_snbp' },
    },
  );
  check(snbpRes, {
    'bandingkan snbp 200': (r) => r.status === 200,
  });

  const snbtBody = JSON.stringify({
    jalur: 'snbt',
    skor: {
      skor_total: 650,
      pu: 650,
      ppu: 650,
      pbm: 650,
      pk: 650,
      literasi_bahasa_indonesia: 650,
      literasi_bahasa_inggris: 650,
      penalaran_matematika: 650,
    },
  });
  const snbtRes = http.post(
    `${BASE_URL}/ptn/115/prodi/2476/bandingkan`,
    snbtBody,
    {
      headers: { 'Content-Type': 'application/json' },
      tags: { endpoint: 'bandingkan_snbt' },
    },
  );
  check(snbtRes, {
    'bandingkan snbt 200': (r) => r.status === 200,
  });

  if (SLEEP_SECONDS > 0) {
    sleep(SLEEP_SECONDS);
  }
}
