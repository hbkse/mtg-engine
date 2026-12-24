use crate::helpers::*;
use crate::ids::GALE_WATERDEEP_PRODIGY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Gale, Waterdeep Prodigy: Whenever you cast an instant or sorcery spell from your hand, you may cast up to one target card of the other type from your graveyard. If a spell cast from your graveyard this way would be put into your graveyard, exile it instead.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    // "Of the other type": a sorcery card if the spell is an instant, an
    // instant card if it's a sorcery.
    let if_cast = |cast: CardType, other: CardType| {
        ObjectFilter::in_zone(FilterZone::Any)
            .with_type(other)
            .amount_for_it_at_least(
                Amount::IfElse {
                    condition: Box::new(Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(cast),
                    }),
                    then: Box::new(Amount::Fixed(1)),
                    otherwise: Box::new(Amount::Fixed(0)),
                },
                1,
            )
    };
    CardDefinition::creature(GALE_WATERDEEP_PRODIGY, "Gale, Waterdeep Prodigy", "{2}{U}", &["Human", "Wizard"], 1, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(instant_or_sorcery_spell().cast_from_hand()),
                vec![
                    TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().any_of(vec![
                        if_cast(CardType::Instant, CardType::Sorcery),
                        if_cast(CardType::Sorcery, CardType::Instant),
                    ]))
                    .optional(),
                ],
                Effect::may_cast(Objects::Target(0), false).exiled_instead_of_graveyard(),
            )
            .with_text("Whenever you cast an instant or sorcery spell from your hand, you may cast up to one target card of the other type from your graveyard. If a spell cast from your graveyard this way would be put into your graveyard, exile it instead."),
        )
        .with_keywords(&[Keyword::ChooseABackground])
}
