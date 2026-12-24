use crate::helpers::*;
use crate::ids::OUPHE_VANDALS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Ouphe Vandals: {G}, Sacrifice this creature: Counter target activated ability from an artifact source and destroy that artifact if it's on the battlefield. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(OUPHE_VANDALS, "Ouphe Vandals", "{2}{G}", &["Ouphe", "Rogue"], 2, 2)
.with_ability(Ability::activated(vec![mana("{G}"), Cost::SacrificeThis], vec![artifact_ability()], Effect::seq(vec![
    Effect::counter(0),
    // Rule 113.7a: the ability's source, if it's still on the battlefield.
    Effect::Destroy(Objects::CounteredAbilitySources),
])).with_text("{G}, Sacrifice this creature: Counter target activated ability from an artifact source and destroy that artifact if it's on the battlefield. (Mana abilities can't be targeted.)"))
}
