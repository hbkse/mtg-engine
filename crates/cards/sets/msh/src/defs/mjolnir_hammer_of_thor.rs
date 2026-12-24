use crate::helpers::*;
use crate::ids::MJOLNIR_HAMMER_OF_THOR;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mjölnir, Hammer of Thor: When Mjölnir enters, it deals 4 damage to up to one target creature.
// Double all damage equipped creature would deal.
// Equip worthy {1} (A creature is worthy if it's a legendary non-Villain that's red and/or white.)
// {2}{R}, Discard this card: It deals 2 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MJOLNIR_HAMMER_OF_THOR, "Mjölnir, Hammer of Thor", "{3}{R}")
        .legendary()
        .with_subtypes(&["Equipment"])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().optional()],
                Effect::damage(4, 0),
            )
            .with_text("When Mjölnir enters, it deals 4 damage to up to one target creature."),
        )
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                source: ObjectFilter::attached(),
                opponents_only: false,
                to_player: None,
                combat: None,
                to: None,
            },
            instead: Instead::Double,
        }))
        // Rule 700.16: worthy is a legendary non-Villain that's red and/or white.
        .with_ability(Ability::EquipQuality {
            cost: cost("{1}"),
            filter: ObjectFilter::creature()
                .supertype(Supertype::Legendary)
                .not_subtype("Villain")
                .color(Color::Red)
                .color(Color::White),
        })
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}"), Cost::DiscardThis],
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature()),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("{2}{R}, Discard this card: It deals 2 damage to each creature."),
        )
}
