use crate::ids::BRAIN_MAGGOT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brain Maggot: When this creature enters, target opponent reveals their hand and you choose a nonland card from it. Exile that card until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRAIN_MAGGOT, "Brain Maggot", "{1}{B}", &["Insect"], 1, 1)
        .also_type(CardType::Enchantment)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Target(0)),
                        filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Stay,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    // Rule 610.3: until this creature leaves the battlefield.
                    Effect::ExileUntilLeaves {
                        what: Objects::named("taken"),
                        until: Objects::Matching(ObjectFilter::attached_self()),
                    },
                ]),
            )
            .with_text("When this creature enters, target opponent reveals their hand and you choose a nonland card from it. Exile that card until this creature leaves the battlefield."),
        )
}
