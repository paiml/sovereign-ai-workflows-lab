-- M02-01 · Databricks Web SQL Tutorial — Hello World Query
-- Warehouse: Serverless Starter Warehouse (2XS) · DBSQL v2026.48

SELECT
  'Hello, Databricks!' AS greeting,
  current_catalog()    AS active_catalog,
  current_timestamp()  AS executed_at;

-- Verify sample Delta table read in Catalog Explorer
SELECT *
FROM samples.bakehouse.sales_transactions
LIMIT 10;
