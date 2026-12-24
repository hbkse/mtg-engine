use crate::helpers::*;
use crate::ids::GLAMDRING_FOE_HAMMER_GLEAM_OF_DEATH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Glamdring, Foe-hammer: Instant and sorcery spells you cast cost {X} less to cast, where X is equipped creature's power.
// Equip {2}
// // Gleam of Death: Mill six cards, then put all instant and sorcery cards from among them into your hand. (Then exile this card. You may cast the artifact later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        GLAMDRING_FOE_HAMMER_GLEAM_OF_DEATH,
        "Glamdring, Foe-hammer",
        "{2}",
    )
    .legendary()
    .with_subtypes(&["Equipment"])
    .with_ability(Ability::Static(StaticAbility::CostReductionBy {
        spells: instant_or_sorcery_spell(),
        amount: Amount::Quantity {
            of: Objects::Attached,
            what: Quantity::Power,
        },
    }))
    .with_ability(Ability::equip("{2}"))
    .with_adventure(
        CardDefinition::sorcery(
            GLAMDRING_FOE_HAMMER_GLEAM_OF_DEATH,
            "Gleam of Death",
            "{3}{U}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(6),
                }
                .named("milled"),
                Effect::ReturnToHand(Objects::Matching(
                    // Rule 701.17c: wherever they went.
                    ObjectFilter::in_zone(FilterZone::Any)
                        .any_type(&[Instant, Sorcery])
                        .among(Objects::named("milled")),
                )),
            ]),
        ),
    )
}
