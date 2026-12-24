use crate::helpers::*;
use crate::ids::GOBLIN_ARCHAEOLOGIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Goblin Archaeologist: {R}, {T}: Flip a coin. If you win the flip, destroy target artifact and untap this creature. If you lose the flip, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_ARCHAEOLOGIST, "Goblin Archaeologist", "{1}{R}", &["Goblin", "Artificer"], 1, 2)
.with_ability(Ability::activated(vec![mana("{R}"), Cost::Tap], vec![TargetSpec::object(artifact())], Effect::flip_coin(Some(Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::Untap(Objects::This)])), Some(Effect::sacrifice(Objects::This)))).with_text("{R}, {T}: Flip a coin. If you win the flip, destroy target artifact and untap this creature. If you lose the flip, sacrifice this creature."))
}
