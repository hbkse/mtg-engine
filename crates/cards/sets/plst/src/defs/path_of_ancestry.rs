use crate::helpers::*;
use crate::ids::PATH_OF_ANCESTRY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaRider;
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality};

// Path of Ancestry: This land enters tapped.
// {T}: Add one mana of any color in your commander's color identity. When that mana is spent to cast a creature spell that shares a creature type with your commander, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    // Rule 903.4f: without a commander it adds no mana (the ruling).
    CardDefinition::land(PATH_OF_ANCESTRY, "Path of Ancestry")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::mana_ability(
                vec![Cost::Tap],
                Effect::ProduceMana {
                    mana: ManaProduce::CommanderColorIdentity,
                    restriction: None,
                    // Rule 106.6: triggers once for each such mana spent.
                    rider: Some(ManaRider::WhenSpent {
                        on_ability: None,
                        this_turn: false,
                        spells: ObjectFilter::spell()
                            .with_type(CardType::Creature)
                            .shares(
                                SharedQuality::CreatureType,
                                ObjectFilter::in_zone(FilterZone::Any).commander().you_own(),
                            ),
                        effect: Box::new(Effect::scry(1)),
                    }),
                    persistent: false,
                },
            )
            .with_text("{T}: Add one mana of any color in your commander's color identity. When that mana is spent to cast a creature spell that shares a creature type with your commander, scry 1. (Look at the top card of your library. You may put that card on the bottom.)"),
        )
}
