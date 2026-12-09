# Scenarios

Pick **one** of the five scenarios below. Each lists the client's needs, the rules, and sample data with expected results. When you have chosen, submit the **Choose Your Scenario** assignment.

## The five scenarios at a glance
| # | Scenario |
|---|---|
| 1 | **Registration Intake**: clean and summarize an event sign-up feed |
| 2 | **Task Planner**: find what a workshop can start, and what can never start |
| 3 | **Ticket Sales Under Load**: never oversell seats during a rush |
| 4 | **Invoice and Bill Split**: exact money for invoices and shared payments |
| 5 | **Order Lifecycle**: keep an order's status changes valid |

---

## 1. Registration Intake: Clean and summarize an event sign-up feed
An event coordinator receives sign-ups as plain text lines pasted together from several forms. They need a clean attendee list, a ticket count, and a clear explanation of every line that was rejected, without reading the whole feed by hand.

### Client needs
- As a coordinator, I want each line read into a name, email, and ticket count, with names and emails tidied consistently.
- As a coordinator, I want repeat sign-ups from the same person merged so each person appears once.
- As a coordinator, I want every rejected line reported by line number and reason, while the valid lines are still processed.
- As a coordinator, I want a summary of attendees, total tickets, and rejections by reason.

### Rules
- A line is `name|email|tickets`: exactly three fields separated by `|`. A blank line, or a line with any other number of fields, is rejected as **malformed**.
- Trim outer whitespace from each field. Lowercase the email. Do not change the case inside names.
- Check in this order and report the first problem: **bad name** (empty after trimming), **bad email** (not exactly one `@` with nonempty text on both sides), **bad tickets** (not written as a whole number greater than zero).
- Among valid lines with the same email, keep the first and reject later ones as **duplicate**. A rejected line never reserves an email.
- Line numbers start at 1 and count blank lines. The summary lists attendees kept, total tickets kept, and a count for each rejection reason, including zeros. Empty input gives all zeros.

### Sample data
```
  Maya  | MAYA@EXAMPLE.COM | 2
Maya|maya@example.com|1
Lee|lee@example.com|0
Sam|sam.example.com|1

Priya|priya@example.com|3|extra
|ana@example.com|1
Jo|jo@example.com|2
Lee|LEE@EXAMPLE.COM|2
```

**Expected results:** Keep Maya / maya@example.com / 2 (line 1), Jo / jo@example.com / 2 (line 8), and Lee / lee@example.com / 2 (line 9). Rejected: line 2 duplicate, line 3 bad tickets, line 4 bad email, line 5 malformed, line 6 malformed, line 7 bad name. Summary: 3 attendees, 6 tickets; malformed 2, bad name 1, bad email 1, bad tickets 1, duplicate 1.

---

## 2. Task Planner: Find what a workshop can start, and what can never start
A community workshop has tasks that depend on other tasks. A volunteer needs to know what can start now and why something must wait, and the coordinator needs to catch plans that can never be finished.

### Client needs
- As a volunteer, I want the currently available tasks.
- As a coordinator, I want to see which prerequisites each blocked task is missing.
- As a coordinator, I want completed tasks left out of the next-task list.
- As a coordinator, I want to know what would become available if a task were finished.
- As a coordinator, I want a warning about tasks that can never start because of circular dependencies.

### Rules
- Each task has a unique ID and a list of prerequisite IDs, all of which are supplied tasks. Completed IDs are unique and must be supplied tasks; reject an unknown ID.
- A task is available when it is not completed and all its direct prerequisites are completed. Report every unfinished task as available or blocked, naming the missing prerequisites.
- "What would unlock": for an available task, list the unfinished tasks that would become available once it is completed. Asking about a task that is not available is rejected with a reason.
- A task can never start if it is in a circular chain of prerequisites or depends, directly or indirectly, on a task in one. Report all such tasks.

### Sample data
Plan A:

| Task ID | Prerequisites |
|---|---|
| measure | none |
| cut | measure |
| paint | cut |
| assemble | cut, paint |

Plan B:

| Task ID | Prerequisites |
|---|---|
| sand | stain |
| stain | sand |
| ship | stain |
| pack | none |

**Expected results:** Plan A with completed = [measure]: cut is available; paint is blocked by cut; assemble is blocked by cut and paint. Completing cut would unlock paint. With completed = [measure, cut]: paint is available and assemble is blocked by paint. With an empty set, only measure is available. An unknown completed ID is rejected. Plan A has no tasks that can never start. In Plan B, pack is available, and sand, stain, and ship can never start.

---

## 3. Ticket Sales Under Load: Never oversell seats during a rush
A theater sells a limited number of seats online. When a popular show opens, many customers try to buy at the same moment. Selling a seat twice means refunds and angry customers, so the box office needs correct counts even in a rush, and an idea of how the system holds up.

### Client needs
- As a customer, I want my purchase either fully confirmed or clearly refused, never partly filled.
- As the box office, I want never to sell more seats than exist, even when many purchases arrive at once.
- As the box office, I want to see the outcome of every request and how many seats remain.
- As a manager, I want to know how long a large rush takes.

### Rules
- A show has a capacity (a positive whole number). A request has a customer ID and a quantity from 1 through 4; any other quantity is rejected as invalid.
- A request succeeds only if its whole quantity is still available, and then those seats are removed. Otherwise it is rejected as not enough seats and nothing changes. A request for 3 when 2 remain is rejected, even if a later request for 2 would succeed.
- Requests in a rush must be handled at the same time, not one after another in a simple loop. Which customers win may differ from run to run, but the totals may not.
- When a rush ends: seats sold plus seats remaining equals capacity, remaining is never negative, and every confirmed request received exactly its quantity.
- Record how long each rush takes. There is no time limit to pass or fail.

### Sample data
In-order requests against capacity 10:

| Request | Quantity | Expected |
|---|---|---|
| A | 4 | Confirmed, 6 remain |
| B | 4 | Confirmed, 2 remain |
| C | 3 | Rejected: not enough seats, 2 remain |
| D | 2 | Confirmed, 0 remain |
| E | 1 | Rejected: sold out |
| F | 0 | Rejected: invalid quantity |
| G | 5 | Rejected: invalid quantity |

**Expected results:** The table above for in-order requests. Then rushes of simultaneous requests: capacity 100 with 1,000 requests of 1 seat each gives exactly 100 confirmed, 900 rejected, 0 remaining. Capacity 50 with 200 requests of 2 seats each gives exactly 25 confirmed and 175 rejected. A rush with mixed quantities of 1 through 4 must still satisfy sold plus remaining equals capacity. Repeat each rush many times, such as 100 runs, and the counts must be right every time.

---

## 4. Invoice and Bill Split: Exact money for invoices and shared payments
A catering company invoices events with line items, a volume discount, and sales tax. Prices and the tax rate arrive as text, bills are often split among several payers, and the cents must add up exactly or accounting rejects the invoice.

### Client needs
- As an accountant, I want prices and the tax rate read from text and every amount computed exactly, with no rounding drift.
- As a client, I want an itemized invoice showing subtotal, discount, tax, and total in dollars and cents.
- As a client, I want the total split among payers so the shares add up to exactly the total.
- As an accountant, I want bad input rejected rather than producing a wrong total.

### Rules
- A unit price is text with digits, a decimal point, and exactly two digits after it, such as `18.50`. The tax rate is text for a percentage with up to two digits after the decimal point, such as `8.25`. A quantity is a whole number of at least 1.
- Subtotal is the sum of quantity times price.
- Discount: a subtotal of 100.00 or more gets 5% off, and a subtotal of 500.00 or more gets 10% off instead (not both). The discount is rounded to the nearest cent, with halves rounded up.
- Tax is the tax rate applied once to the subtotal after the discount (not per item), rounded to the nearest cent with halves rounded up.
- Total is subtotal minus discount plus tax. Show every amount with exactly two digits after the decimal point.
- Splitting among N payers (a whole number of at least 1): each share is the total divided by N rounded down to a cent, and the leftover cents go one each to the first payers in order. The shares must add up to exactly the total.
- Reject a malformed or negative price, a malformed tax rate, a quantity below 1, or N below 1, with a reason.

### Sample data
| Invoice | Items (quantity x price) | Tax rate | Payers | Expected |
|---|---|---|---|---|
| A | 3 x 18.50, 10 x 3.25, 2 x 24.00 | 8.25 | 4 | Subtotal 136.00, discount 6.80, tax 10.66, total 139.86. Shares 34.97, 34.97, 34.96, 34.96 |
| B | 3 x 18.50, 10 x 3.25, 2 x 24.00 | 7.5 | 4 | Subtotal 136.00, discount 6.80, tax 9.69, total 138.89. Shares 34.73, 34.72, 34.72, 34.72 |
| C | 1 x 100.00 | 8.25 | 3 | Subtotal 100.00, discount 5.00, tax 7.84, total 102.84. Shares 34.28, 34.28, 34.28 |
| D | 1 x 99.99 | 8.25 | 2 | Subtotal 99.99, discount 0.00, tax 8.25, total 108.24. Shares 54.12, 54.12 |
| E | 1 x 2.00 | 8.25 | 2 | Subtotal 2.00, discount 0.00, tax 0.17, total 2.17. Shares 1.09, 1.08 |
| F | 1 x 100.10 | 8.25 | 4 | Subtotal 100.10, discount 5.01, tax 7.84, total 102.93. Shares 25.74, 25.73, 25.73, 25.73 |
| G | 5 x 100.00 | 8.25 | 7 | Subtotal 500.00, discount 50.00, tax 37.13, total 487.13. Shares 69.59 for each of 7 |

**Expected results:** The table above. A price of `18.5`, `18.505`, `-1.00`, or `abc`, a tax rate of `abc`, a quantity of 0, or 0 payers is rejected with a reason.

---

## 5. Order Lifecycle: Keep an order's status changes valid
An online shop moves each order through stages. Staff sometimes click the wrong button. The shop needs the system to refuse actions that make no sense, such as shipping an unpaid order, to keep a history of what happened, and to stay safe when the business adds a new stage.

### Client needs
- As staff, I want only sensible actions allowed for an order's current status, with a clear reason when one is refused.
- As a customer service rep, I want the full history of an order's status changes.
- As a manager, I want to add a new status, such as Returned, without silently missing a place that must handle it.

### Rules
- Statuses: Placed, Paid, Shipped, Delivered, Cancelled, Refunded. New orders start as Placed.
- Actions and what they do: pay (Placed to Paid); ship (Paid to Shipped); deliver (Shipped to Delivered); cancel (Placed to Cancelled, or Paid to Refunded); refund (Delivered to Refunded).
- Any other combination is refused with a reason naming the action and the current status. Cancelled and Refunded are final: no action works on them.
- Refuse an unknown order ID or an unknown action with a reason.
- Every successful change is added to the order's history (action, old status, new status). Refused actions are not added.

### Sample data
| Order | Actions in order | Expected |
|---|---|---|
| 1001 | pay, ship, cancel, deliver, refund, pay | Paid, Shipped, cancel refused (Shipped orders cannot be cancelled), Delivered, Refunded, pay refused (Refunded is final). History has 4 entries. |
| 1002 | ship, cancel, pay | ship refused (order is Placed, not Paid), Cancelled, pay refused (Cancelled is final). History has 1 entry. |
| 1003 | pay, cancel | Paid, then Refunded. History has 2 entries. |
| 9999 | pay | Refused: unknown order |
| 1004 | teleport | Refused: unknown action |
