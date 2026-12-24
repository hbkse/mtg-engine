use crate::helpers::*;
use crate::ids::JASMINE_BOREAL_OF_THE_SEVEN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Jasmine Boreal of the Seven: {T}: Add {G}{W}. Spend this mana only to cast creature spells with no abilities.
// Creatures you control with no abilities can't be blocked by creatures with abilities.
pub fn card() -> CardDefinition {
    let plain = || ObjectFilter::creature().with_no_abilities();
    CardDefinition::creature(
        JASMINE_BOREAL_OF_THE_SEVEN,
        "Jasmine Boreal of the Seven",
        "{1}{G}{W}",
        &["Human", "Druid"],
        2,
        4,
    )
    .legendary()
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Green, ManaType::White]),
        restriction: Some(ManaRestriction {
            spells: Some(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .with_no_abilities(),
            ),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: plain().you_control(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().except(plain())),
    }))
}
