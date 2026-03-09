This is a [Next.js](https://nextjs.org) project bootstrapped with [`create-next-app`](https://nextjs.org/docs/app/api-reference/cli/create-next-app).

## Getting Started

First, run the development server:

```bash
npm run dev
# or
yarn dev
# or
pnpm dev
# or
bun dev
```

Open [http://localhost:3000](http://localhost:3000) with your browser to see the result.

You can start editing the page by modifying `app/page.tsx`. The page auto-updates as you edit the file.

This project uses [`next/font`](https://nextjs.org/docs/app/building-your-application/optimizing/fonts) to automatically optimize and load [Geist](https://vercel.com/font), a new font family for Vercel.

## Learn More

To learn more about Next.js, take a look at the following resources:

- [Next.js Documentation](https://nextjs.org/docs) - learn about Next.js features and API.
- [Learn Next.js](https://nextjs.org/learn) - an interactive Next.js tutorial.

You can check out [the Next.js GitHub repository](https://github.com/vercel/next.js) - your feedback and contributions are welcome!

## Deploy on Vercel

The easiest way to deploy your Next.js app is to use the [Vercel Platform](https://vercel.com/new?utm_medium=default-template&filter=next.js&utm_source=create-next-app&utm_campaign=create-next-app-readme) from the creators of Next.js.

Check out our [Next.js deployment documentation](https://nextjs.org/docs/app/building-your-application/deploying) for more details.

## Backend & Mocks

This frontend can run without a backend for development: when the environment variable `NEXT_PUBLIC_API_URL` is empty or the backend is unreachable, the app will automatically fall back to built-in mock data for dashboards, categories, and transactions.

- To point the frontend at a real backend, set `NEXT_PUBLIC_API_URL` in your environment (see `.env.example`).
- If the frontend is using mock data you'll see an "Offline — using mock data" badge on the Dashboard.

Example `.env` (copy from `.env.example`):

```env
NEXT_PUBLIC_API_URL=https://api.your-backend.example
```

Notes:
- For production, replace the client-side mock cookie approach with a secure server-side session.
- Middleware is configured to check a simple `finedge_user` cookie for basic route protection during development.

## Deployment

Docker (production-like):

Build the image and run:

```bash
cd finedge_web
docker build -t finedge-web .
docker run -e NEXT_PUBLIC_API_URL=https://api.your-backend.example -p 3000:3000 finedge-web
```

Using docker-compose (from repository root):

```bash
NEXT_PUBLIC_API_URL=https://api.your-backend.example docker-compose up --build
```

Vercel: create a project pointing to this repository and set `NEXT_PUBLIC_API_URL` in Vercel environment variables. The included `vercel.json` is minimal; Vercel will detect Next.js automatically.


