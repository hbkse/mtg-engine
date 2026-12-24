use crate::ids::DEVOURER_OF_DESTINY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Devourer of Destiny: You may reveal this card from your opening hand. If you do, at the beginning of your first upkeep, look at the top four cards of your library. You may put one of those cards back on top of your library. Exile the rest.
// When you cast this spell, exile target permanent that's one or more colors.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOURER_OF_DESTINY,
        "Devourer of Destiny",
        "{5}{C}{C}",
        &["Eldrazi"],
        6,
        6,
    )
    // Rules 103.6b / 603.7: revealed before the first turn, "your first
    // upkeep" is the next one of yours that begins.
    .with_ability(Ability::Static(
        StaticAbility::may_reveal_from_opening_hand_at(
            DelayedAt::NextTime(Box::new(Trigger::step_begins(Step::Upkeep, Who::You))),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library(),
                min: 0,
                max: 1,
                destination: CardDestination::TopOfLibrary,
                rest: RestDestination::Exile,
                together: vec![],
            },
        ),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with(Predicate::Color(Color::ALL.to_vec())),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When you cast this spell, exile target permanent that's one or more colors."),
    )
}
