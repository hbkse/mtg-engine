use crate::ids::BILBO_THIEF_IN_THE_NIGHT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bilbo, Thief in the Night: Spells you cast from anywhere other than your hand cost {1} less to cast.
// Whenever Bilbo attacks, you may cast an artifact, instant, or sorcery spell from your graveyard. If an instant or sorcery spell cast this way would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BILBO_THIEF_IN_THE_NIGHT,
        "Bilbo, Thief in the Night",
        "{1}{U}",
        &["Halfling", "Rogue"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::in_zone(FilterZone::Any).not_cast_from_hand(),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                // Rule 608.2g: one choice, which spell or none. Rule 601.3:
                // the spell's types as it's cast, not the card's.
                Effect::may_cast(
                    Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                    false,
                )
                .casting_spells(ObjectFilter::spell().any_type(&[Artifact, Instant, Sorcery])),
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::CastThisWay,
                        filter: ObjectFilter::spell().any_type(&[Instant, Sorcery]),
                    },
                    Effect::exile_instead_of_graveyard(Objects::CastThisWay),
Effect::seq(vec![]),
),
            ]),
        )
        .with_text("Whenever Bilbo attacks, you may cast an artifact, instant, or sorcery spell from your graveyard. If an instant or sorcery spell cast this way would be put into your graveyard, exile it instead."),
    )
}
