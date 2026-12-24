use crate::ids::GRIEF;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grief: Menace
// When this creature enters, target opponent reveals their hand. You choose a nonland card from it. That player discards that card.
// Evoke—Exile a black card from your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIEF, "Grief", "{2}{B}{B}", &["Elemental", "Incarnation"], 3, 2)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("When this creature enters, target opponent reveals their hand. You choose a nonland card from it. That player discards that card."),
        )
        .evoke_with(
            "",
            vec![Cost::ExileMatching(
                ObjectFilter::card_in_hand().you_own().color(Color::Black),
            )],
            "Exile a black card from your hand",
        )
}
