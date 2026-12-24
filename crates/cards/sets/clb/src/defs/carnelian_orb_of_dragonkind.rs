use crate::helpers::*;
use crate::ids::CARNELIAN_ORB_OF_DRAGONKIND;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRider, ManaType::*};
use mtg_engine_core::target::ObjectFilter;

// Carnelian Orb of Dragonkind: {T}: Add {R}. If that mana is spent on a Dragon creature spell, it gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        CARNELIAN_ORB_OF_DRAGONKIND,
        "Carnelian Orb of Dragonkind",
        "{2}{R}",
    )
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![Red]),
        restriction: None,
        rider: Some(ManaRider::SpellGainsKeyword {
            spells: ObjectFilter::spell().with_type(Creature).subtype("Dragon"),
            keyword: Haste,
            lasts: false,
        }),
        persistent: false,
    }))
}
