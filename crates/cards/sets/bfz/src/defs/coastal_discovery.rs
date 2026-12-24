use crate::ids::COASTAL_DISCOVERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Coastal Discovery: Draw two cards.
// Awaken 4—{5}{U} (If you cast this spell for {5}{U}, also put four +1/+1 counters on target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COASTAL_DISCOVERY, "Coastal Discovery", "{3}{U}")
        .spell(vec![], Effect::draw(2))
        .awaken(4, "{5}{U}")
}
