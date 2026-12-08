# 2026-12-04-inventory-mcp-server

![](IMG_5056.PNG)

![](IMG_5057.PNG)

[ALP](ALP)

![](4.06.04.png)

![](4.11.36.png)

![](4.18.13.png)

![](4.18.20.png)

![](4.18.29.png)

![](4.18.48.png)

![](4.20.20.png)

![](4.20.57.png)

> The server is connected. How do I use it?

To use your new **Inventory Manager** server, you need to bridge the gap between your **Intent** (the human need) and the **Source** (the machine-executable tool).

Since you are using a Web UI that allows adding an MCP server by URL, here is the workflow to interact with it:

### 1. Connection
In your Web UI's "Add MCP Server" section:
- **Type**: Select `SSE` or `Streamable HTTP`.
- **URL**: Enter `http://localhost:3000/mcp`
- **Note**: If your UI asks for a specific endpoint, ensure it points to the root `/mcp` where your `axum` router is listening.

### 2. The Interaction (How to talk to the AI)
Once connected, the AI agent will automatically "see" the `update_stock` tool because your code used `schemars` to generate the JSON Schema. You don't need to explain *how* the code works; you only need to provide the **Intent**.

**Try these prompts in your UI:**

*   **Direct Command:** `"Update the stock for Apple (APP-001) by adding 20 units."`
*   **Contextual Request:** `"We just received a shipment of 50 oranges. Update the inventory."`
*   **Error Handling:** `"Try to update the stock for a product that doesn't exist."` (The AI will see the "Product SKU not found" error and can then ask you for the correct SKU).

### 3. What happens under the hood (The "How")
Because you built this following the **ALP Style Guide**, the flow is highly efficient:

1.  **Discovery**: Your UI connects to `http://localhost:3000/mcp`. The server responds with a list of tools. The AI sees: `update_stock` (Description: "Updates the stock level for a specific product").
2.  **Mapping**: You type a prompt. The AI maps your human **Domain** (shipping oranges) to the server's **Type** (`update_stock`).
3.  **Synthesis**: The AI generates the specific arguments: `{"sku": "ORG-002", "adjustment": 50}`.
4.  **Execution**: Your Web UI sends a JSON-RPC request to your Docker container. The `InventoryManager` logic runs, updates the `RwLock` in memory, and sends back a success message.
5.  **Feedback**: The AI receives the success message and tells you: *"I've updated the orange inventory to 80 units."*

### 4. ALP Verification
To ensure the system is working correctly according to your style guide, check these three things:
- **Source Truth**: Does the `update_stock` function actually change the quantity in the `db` vector? (Verify by asking the AI to "List all products" if you add a list tool later).
- **Zero Noise**: Notice that you didn't have to write any comments in `main.rs` to tell the AI how to use the tool; the `description` attribute in the `#[tool]` macro handled that.
- **Domain Alignment**: If the AI fails to understand "add 20 units," it means the **Type** (the `StockUpdate` struct) doesn't perfectly mirror the **Domain** (the way humans describe warehouse actions). You would then refine the struct or the tool description.


[AI](AI)
