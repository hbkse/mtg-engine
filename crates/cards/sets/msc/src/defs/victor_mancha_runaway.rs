use crate::ids::VICTOR_MANCHA_RUNAWAY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Victor Mancha, Runaway: When Victor Mancha enters, exile target card from your graveyard. You may play it for as long as you control Victor Mancha.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VICTOR_MANCHA_RUNAWAY,
        "Victor Mancha, Runaway",
        "{5}",
        &["Human", "Hero"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own(),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileYouControlSource,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("When Victor Mancha enters, exile target card from your graveyard. You may play it for as long as you control Victor Mancha."),
    )
}
