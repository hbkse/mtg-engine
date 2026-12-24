use crate::ids::SHADOW_RIDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Shadow Rider: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHADOW_RIDER, "Shadow Rider", "{2}{B}{B}", &["Knight"], 3, 3)
        .with_ability(Ability::flanking())
}
