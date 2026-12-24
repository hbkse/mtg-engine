use crate::helpers::*;
use crate::ids::SUNDERING_TITAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;

// Sundering Titan: When this creature enters or leaves the battlefield, choose a land of each basic land type, then destroy those lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUNDERING_TITAN, "Sundering Titan", "{8}", &["Golem"], 7, 10)
.also_type(CardType::Artifact)
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_leaves()]), vec![], Effect::seq(vec![
    Effect::choose_one_of_each(PlayerRef::Controller, land(), each_basic_land_type()).named("chosen"),
    Effect::Destroy(Objects::named("chosen")),
])).with_text("When this creature enters or leaves the battlefield, choose a land of each basic land type, then destroy those lands."))
}
