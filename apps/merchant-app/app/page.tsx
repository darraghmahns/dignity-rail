export default function HomePage() {
  return (
    <main>
      <section className="phone">
        <span className="pill">Merchant App</span>
        <h1>Redeem voucher</h1>
        <p className="muted">
          QR scan, manual code entry, and settlement confirmation live here.
        </p>
        <div className="panel">
          <strong>Next implementation targets</strong>
          <p className="muted">
            Merchant auth, claim verification, redemption submit, and recent
            settlement history.
          </p>
        </div>
      </section>
    </main>
  );
}

