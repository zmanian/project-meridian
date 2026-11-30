# Game Design Document — Project Meridian

## 1. Vision & Literary DNA

**Project Meridian** is a Stellaris-inspired 4X grand strategy game built to unfold over **days** of persistent play (or real-time-with-pause solo play), where your empire runs autonomously on your policies and **Named Minds** while you are away, and you log in to **optimize planetary supply chains, direct deep research & 3-tier Ascension, negotiate high-stakes diplomacy, and command ~2-minute turn-based Orbital & Planetary tactical battles**.

### Literary & Thematic Synthesis
Rather than generic space-opera tropes, Project Meridian synthesizes four complementary sci-fi pillars across the arc of a campaign:
- **Early Game (*The Expanse* + Stellaris Opening)**: Peaceful 1-planet start, hard-sci-fi orbital Δv mechanics, procedural star classes/planets/moons, Fog of War surveying, and belt/moon vs. biosphere resource interdependence.
- **Mid Game (*Dune* + *A Memory Called Empire* + *The Dark Forest*)**: Exotic resource monopolies, layered Vassalage/Subjugation contracts, First Contact protocols, deterrence & covert sabotage, and galactic conventions against city devastation.
- **Late Game (*The Culture* by Iain M. Banks)**: Named autonomous **Minds**, **General Systems Vehicles (GSVs)**, constructible **Orbitals**, **Special Circumstances** covert diplomacy, Displacer/Effector/Gridfire orbital tech, and **Subliming** as a non-conquest endgame.
- **Galactic Geography & Crises (*Zones of Thought* + *Revelation Space* + *Excession*)**: Extinct **Precursor** vaults, dormant **Stagnant Ascendancies** that can Awaken, **Zones of Thought** galactic bands, and threshold-triggered **Outside Context Problems** & **Hegemonizing Swarms**.

### Explicit Non-Goals (What We Cut)
- **No Starship Designer**: No component slots, hull micro-management, or tedious refit loops.
- **No Rock-Paper-Scissors Counters**: Advantages come from **orbital mechanics, Δv, gravity wells, lunar cover, elevation topology, fortifications, shields, tech tier, and ascension powers**.
- **No Choice Overload in Combat**: Compact 3–5 unit engagements, deterministic damage/push previews, ~2-minute turn limits.

---

## 2. Campaign Pacing & Opening Flow

### The Stellaris Opening Loop (`✅ Live`)
1. **Homeworld First**: Start peacefully with 1 star system (*Sol Prime*) and 1 planet (*Terra Nova*). Optimize districts and Governor policy.
2. **Start the Tech Tree**: Research starts idle so your first strategic choice sets your empire's trajectory.
3. **Exploration & Fog of War**: Neighboring stars start `? Uncharted`. Send your Survey Wing to map star classes, planets, moons, orbital drift profiles, and **Orbital Anomalies**.
4. **First Contact → Diplomacy & Combat Later**: Alien empires remain hidden until discovered via exploration. Wars, alliances, subjugation, and crises unfold organically as borders meet.

### Multi-Day Autonomous Play
- **Solo / Local Mode (`✅ Live`)**: Real-time (`1x`/`2x`/`4x`) with Stellaris-style pause; auto-pauses when entering a tactical battle.
- **Persistent Multi-Day Mode (`📋 Planned`)**: Slow continuous ticks (e.g., 1 game-day per real hour), per-player Fog-of-War Loro CRDT sync, and async tactical battle windows with Standing Doctrine auto-resolve fallback.
- **Named Minds (`📋 Planned`, *The Culture*)**: Late-game planets, Orbitals, and GSVs can be governed by eccentric **Named Minds** (e.g., *Gravity Was Optional*, *Quietly Observing Your Borders*) with distinct autonomous traits while you are offline.

---

## 3. Procedural Solar Systems & Galactic Geography

### Procedural Stars, Planets & Moons (`✅ Live`)
Every star system generates a unique astronomical layout that directly governs its Orbital Tactical Combat:
- **Star Classes**: `RedDwarf`, `YellowMainSequence`, `BlueGiant`, `NeutronStar` — determines stellar mass and custom orbital ring drift rates (e.g., `BlueGiant`: `+3/+2/+1/0` vs. `RedDwarf`: `+2/+1/0/0`).
- **3 or 4 Concentric Orbital Rings** populated with **1–4 Planets** (`Terrestrial`, `GasGiant`, `IceWorld`, `Barren`) and **0–3 Moons** per planet.
- **Colonizable Frontier Worlds**: Procedural `Terrestrial` and `IceWorld` planets spawn with randomized traits and moon-boosted district capacities.

### Galactic Geography & Megastructures (`📋 Planned`)
- **Zones of Thought (*Vernor Vinge*)**: Core systems (*Slow Core*) dampen high-tier Ascension/AI powers and favor kinetic/fortified play; Outer Rim systems (*Beyond*) amplify Ascension, hyperlane speed, and high-risk anomalies.
- **Orbitals (*The Culture*)**: Constructible ring-band habitats placed in empty star-system rings—high capacity and immune to ground-invasion devastation (defended purely in Orbital Space Combat).
- **Farcaster Web & Ring Hubs (*Hyperion* / *The Expanse*)**: Late-game transit megastructures that link planetary supply chains instantaneously—at the risk of economic shock if the central hub is severed.

---

## 4. Economy, Production Optimization & Devastation

### Resource Tiers (`✅ Live`)
- **Tier 1 (Raw)**: `Energy`, `Minerals`, `Organics`.
- **Tier 2 (Refined & Strategic)**: `Alloys` (from Minerals), `Research`, `Unity`, and `Exotics` (rare system/planet deposits required for Dreadnoughts, Ascension Tier III, and Relic Triumphs).
- **Supply Chain Synergies**: Pairing Mining worlds with Forge worlds (or researching `Orbital Supply Relays`) reduces Foundry mineral upkeep by 20% and boosts Alloy output.
- **Autonomous Governors**: `Balanced`, `ForgeWorld`, `ResearchSpire`, `Extraction`, `Manual`.

### City Devastation & Reconstruction (`✅ Live`)
- **Economic Cost of War**: Orbital Bombardment and heavy Siege fighting inside planetary Cities and Military Bases inflict **Planetary Devastation (`0–100%`)**, reducing all planetary outputs by up to **-75%**.
- **Recovery**: Planets slowly rebuild over time (faster with autonomous Governors or the *Emergency Reconstruction* Edict) or can be actively repaired with Minerals.
- **Galactic Convention Sanctions (`📋 Planned`, *Dune*)**: Flattening enemy cities with Orbital Bombardment generates diplomatic outrage from peaceful empires, rewarding surgical ground invasions.

### Exotic Monopolies & Trade Guilds (`📋 Planned`, *Dune* / *Vinge*)
- Concentrating rare Exotics in key chokepoints drives realpolitik tribute wars and embargoes.
- **Nomadic Trade Guilds (*Qeng Ho*)**: Neutral interstellar merchants offering Exotics, trade relays, and rare tech insights.

---

## 5. Deep Tech Tree, 3-Tier Ascension & Boosts

### 30-Tech Branching DAG (`✅ Live`)
10 interlocking technologies across 3 domains (`Astrophysics`, `Industry`, `Society`) spanning Tiers 1–4, unlocking unit classes (`Artillery`, `Carrier`, `Dreadnought`), supply chains, Exotics harvesting, siege engineering, and Ascension gateways.

### 3-Tier Ascension Paths (`✅ Live`)
Choose one transformative identity at Tier I and ascend through Tier II and Tier III:
1. **Psionic**: Research & Unity surge; *Psionic Shift* orbital/ground telekinesis.
2. **Synthetic**: Massive Alloy & Mineral industrialization; *Overclock* combat boost (`📋 Planned`: *TechnoCore* AI agenda quests).
3. **Bio-Mastery**: Organics & massive unit HP; *Bio-Regen* aura (`📋 Planned`: *Children of Time* uplifted species & regenerating organic hulls).
4. **Voidborn**: Energy & orbital mastery; *Void Anchor* Δv drain (`📋 Planned`: constructible *Culture* Orbitals).

### Empire Boosts, Edicts & Relics (`✅ Live`)
- **Timed Edicts (Unity Sinks)**: *Foundry Overdrive* (`+35% Alloys`), *Research Grants* (`+35% Research`), *Survey Thrusters* (`+45% Fleet Speed`), *Emergency Reconstruction* (`2× Repair`), and the unlockable **Precursor Relic Triumph** (`+25% All Output`).
- **Tech Insights (`📋 Planned`)**: Anomalies and Quests grant Eureka progress bursts toward specific DAG nodes.

---

## 6. Tactical Combat Subgames (~2 Minutes, No Ship Designer)

### A. Solar System Orbital Combat (`✅ Live`)
Played on a circular **3–4 Ring × 8 Sector** live orrery around the system's star:
- **Living Orrery & Custom Drift**: Ships *and* planets revolve counter-clockwise each round at the star's custom ring drift rate.
- **Delta-V (Δv) Fuel Economy**: Coasting along natural drift is free (`0 Δv`); prograde/retrograde burns cost `1 Δv`; Hohmann ring transfers cost `2 Δv`.
- **Gravity Slingshots & Lunar Cover**: Burning from a **Gas Giant** or multi-moon planet cuts ring-transfer cost to `1 Δv`; defending in a planet sector with moons grants `-1` Lunar Cover; firing inward from High Orbit grants `+1` Gravity Well advantage.
- **Iconic Ship Classes**: `Corvette`, `Cruiser`, `Artillery`, `Carrier`, `Dreadnought` (`📋 Planned`: `GSV` mobile-civilization flagship + late-game *Culture* abilities: **Displacer** wormhole teleport, **Effector** Δv hack, and telegraphed **Gridfire**).

### B. Planetary Ground Combat (`✅ Live`)
Played on a **7×7 Topographic Relief Map** where **defense is stronger than offense**:
- **Elevation Topology**: Lowlands (`H0`), elevated Ridges (`▲H1`, `+1` downhill / `-1` uphill & extra move cost), impassable Mountain Peaks (`H2`).
- **Fortifications**: **Cities** (`-2 dmg`, `+1 VP/turn`), **Military Bases** (`-2 dmg`, `+1 HP/turn` regen), **Strongpoints** (`-3 dmg` + adjacent counter-fire).
- **Orbital Bombardment vs. Planetary Shields**: Orbital supremacy grants 3 heavy `4 dmg` Orbital Strikes that shatter Strongpoints—**completely blocked** by the defender's pulsing radius-2 **Planetary Shield Dome** until ground forces (`Infantry`, `Armor`, `SiegeArtillery`, Ascended `Specialists`) destroy the **Shield Generator**.

---

## 7. Characters, Exploration, Quests & Antagonists

### Leaders & Painted Character Art (`✅ Live`)
- **Empire Council**: *Director Elena Vance* (Economy/Governance), *Dr. Aris Thorne* (Exploration/Anomalies), *High Admiral Marcus Kael* (Orbital/Ground Combat). Leaders gain XP and scale empire traits.
- **Procedural Orbital Anomalies**: Tailored to each system's astronomy (*Neutron Pulse Derelict*, *Lunar Precursor Vault*, *Jovian Atmospheric Spire*, *Ancient Listening Relay*) with illustrated choice modals.
- **Quest Chains**: *Second Sunrise* (Explore & Colonize), *Echoes of the Precursors* (3 Clues → unseals the hidden Precursor Homeworld), *Voices in the Dark* (First Contact), *Threshold of Apotheosis* (Ascension).

### Extinct & Stagnant Civilizations (`✅ Live`)
- **Extinct Precursors (*Meridian Vault*)**: Sealed behind the Precursor Quest Chain; unsealing it reveals the **Aethelgard Relic World** Ecumenopolis and unlocks the **Precursor Relic Triumph**. (`📋 Planned`: *Sublimed* pristine Precursor worlds.)
- **Stagnant Ascendancy (*The Echelon Keepers*)**: Dormant Fallen Empire in *Sanctum Prime* with Tier-4 tech, Voidborn Tier III, and a Dreadnought Armada. Refuses normal alliances, answers **Petitions for Ancient Knowledge** (`60 Unity`), and **Awakens** into an Awakened Empire if provoked or challenged by a Tier-III Ascended rival.

### Antagonist Archetypes & Crises (`📋 Planned`, *The Culture* + *Reynolds* + *Liu*)
1. **Idiran Crusaders**: Fanatical immortal zealots with minimal War Exhaustion and ultra-tough ground armies.
2. **Affront Bullies**: Swaggering expansionists who demand subjugation and meddle with Precursor relics—prime targets for Δv outmaneuvering and covert Vassal rebellions.
3. **Azad Stratocracy**: Heavily fortified worlds that collapse or flip peacefully if you outplay their champion in a decisive tactical/SC challenge.
4. **Homomda Elders**: Cold realpolitik near-peers who subsidize your rivals if you snowball too aggressively.
5. **Special Circumstances (SC) & Deterrence**: Covert operations (*Cultural Hegemony*, *Sabotage Planetary Shield* before invasion, *Sophon Research Disruption*, *Proxy Uplift*).
6. **Endgame Crises & Subliming**: **Hegemonizing Swarms** (strip-mining asteroids/moons and altering orbital maps), **Inhibitor / Excession** threshold catalysts, and the **Subliming Victory Protocol** as a transcendent alternative to conquest.

---

## 8. Implementation Status & Roadmap

- **Milestone 1–2 (`✅ Live`)**: Authoritative Rust simulation (`sim-core`), Orbital Δv & Ground Topology engine (`tactical`), Loro CRDT sync + SQLite persistence (`sync-crdt`, `server`), high-DPI animated React + Canvas frontend (`web`), 30-tech DAG, 3-tier Ascension, procedural stars/planets/moons, City Devastation, Leaders & painted portraits, Anomalies, Boosts/Edicts, Quests, Stagnant Fallen Empire, and hidden Extinct Precursor Vault.
- **Milestone 3 (`📋 Next`)**: *Culture* & *Dune* Diplomacy/Antagonist Expansion — Special Circumstances covert ops, Named Minds, Constructible Orbitals, GSV flagship, Displacer/Effector/Gridfire abilities, layered Vassal contracts, and *Idiran / Azad / Hegemonizing Swarm* archetypes.
- **Milestone 4 (`📋 Planned`)**: Persistent Multi-Day Multiplayer — multi-empire login, per-player Fog-of-War CRDT sync, browser-side Loro WASM offline queue, async tactical battle windows, Zones of Thought, and Subliming Endgame.
