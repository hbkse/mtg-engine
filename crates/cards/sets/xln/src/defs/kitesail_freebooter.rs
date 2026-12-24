use crate::ids::KITESAIL_FREEBOOTER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kitesail Freebooter: Flying
// When this creature enters, target opponent reveals their hand. You choose a noncreature, nonland card from it. Exile that card until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITESAIL_FREEBOOTER,
        "Kitesail Freebooter",
        "{1}{B}",
        &["Human", "Pirate"],
        1,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                // Rule 701.20b: the revealed hand stays put; the chosen card
                // is "that card" for the exile.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand()
                        .not_type(CardType::Creature)
                        .not_type(CardType::Land),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                // Rule 610.3: exiled until this creature leaves the
                // battlefield (not at all if it already has).
                Effect::Exile {
                    what: Objects::named("taken"),
                    until_source_leaves: true,
                },
            ]),
        )
        .with_text("When this creature enters, target opponent reveals their hand. You choose a noncreature, nonland card from it. Exile that card until this creature leaves the battlefield."),
    )
}
