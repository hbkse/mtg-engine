use crate::ids::CLOAK_AND_DAGGER_ENTWINED;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate, TargetSpec};

// Cloak and Dagger, Entwined: Deathtouch, lifelink
// When Cloak and Dagger enter, choose target opponent and up to one target creature they control. They reveal their hand. You may exile a nonland card from their hand or the chosen creature until Cloak and Dagger leave the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOAK_AND_DAGGER_ENTWINED,
        "Cloak and Dagger, Entwined",
        "{1}{W}{B}",
        &["Human", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Deathtouch, Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::opponent(),
                // Rule 601.2c: "they" is the opponent chosen first.
                TargetSpec::object(ObjectFilter::creature().controlled_by_target(0)).optional(),
            ],
            Effect::seq(vec![
                // Their hand, revealed (rule 701.20a), and the chosen
                // creature are what may be chosen from: one of them, or
                // nothing ("you may").
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::card_in_hand()
                            .not_type(Land)
                            .owned_by(ControllerFilter::TargetPlayer(0)),
                        ObjectFilter::creature().with(Predicate::IsTarget(1)),
                    ]),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                // Rule 610.3: it returns to the zone it came from.
                Effect::Exile {
                    what: Objects::named("chosen"),
                    until_source_leaves: true,
                },
            ]),
        )
        .with_text("When Cloak and Dagger enter, choose target opponent and up to one target creature they control. They reveal their hand. You may exile a nonland card from their hand or the chosen creature until Cloak and Dagger leave the battlefield."),
    )
}
