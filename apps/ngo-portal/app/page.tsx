const checkpoints = [
  "Create and fund a restricted voucher campaign",
  "Upload beneficiaries and issue claim codes",
  "Approve merchants and monitor redemptions",
  "Export donor-grade campaign reporting"
];

export default function HomePage() {
  return (
    <main>
      <div className="shell">
        <section className="hero">
          <div className="eyebrow">NGO Portal</div>
          <h1>Dignity Rail</h1>
          <p className="muted">
            Admin surface for campaign setup, beneficiary issuance, merchant
            approval, and reporting.
          </p>
        </section>
        <section className="grid">
          {checkpoints.map((item) => (
            <article className="card" key={item}>
              <strong>{item}</strong>
            </article>
          ))}
        </section>
      </div>
    </main>
  );
}

