# 原子属性卡

成对桥接文件（`combo_A_B.yaml`）会随原子数量 N 按 O(N²) 膨胀。原子属性卡让每个条目仅描述自身固有物理与逻辑属性，将编写规模收敛至 O(N)。

```yaml
property_card:
  resources:             # 同一主体同一节拍内单值独占的执行端/工具槽位
    actor_primary_hand: occupied_target_a
    actor_secondary_hand: free
    actor_voice: free
  supports: [floor_feet] # 维持当前平衡的支点
  geometry:
    distance: medium     # far | medium | close
    relative_height: high # low | level | high
    facing: front        # front | back | side
    motion_axis: vertical # static | vertical | fine_sweep
  requires: {}           # 成立前提（例如 distance: close）
  priority: 30           # 全局统一数值优先级
```

每张属性卡保持自描述，避免硬编码其他动作的标识符。
