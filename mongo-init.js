db = db.getSiblingDB('portfolio');

db.createCollection('contacts');
db.createCollection('projects');

db.projects.insertMany([
  {
    title: "Buyer Communication Platform",
    description: "Scalable communication system at RapidShyp featuring seller-branded chat, manual call functionality, and automated WhatsApp/SMS/Email notifications for order events.",
    features: [
      "Real-time chat system",
      "Automated message triggers",
      "Webhook integration",
      "Multi-channel notifications"
    ],
    tech: ["Rust", "Actix-Web", "MongoDB", "Redis", "Docker"],
    highlight: true,
    createdAt: new Date()
  },
  {
    title: "Institute Management System",
    description: "Desktop-based management system for Bright Career Institute to handle student records, fee tracking, and staff details with modular design.",
    features: [
      "Student record management",
      "Fee tracking system",
      "Staff management",
      "Modular architecture"
    ],
    tech: ["Java", "AWT", "SQL"],
    highlight: false,
    createdAt: new Date()
  }
]);

db.contacts.createIndex({ "email": 1 });
db.contacts.createIndex({ "created_at": -1 });
db.projects.createIndex({ "highlight": 1 });

print('✅ MongoDB initialized successfully');
