use crate::ids::DEEP_CAVERN_BAT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deep-Cavern Bat: Flying, lifelink
// When this creature enters, look at target opponent's hand. You may exile a nonland card from it until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEEP_CAVERN_BAT, "Deep-Cavern Bat", "{1}{B}", &["Bat"], 1, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Target(0)),
                        filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                        min: 0,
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
            .with_text("When this creature enters, look at target opponent's hand. You may exile a nonland card from it until this creature leaves the battlefield."),
        )
}
