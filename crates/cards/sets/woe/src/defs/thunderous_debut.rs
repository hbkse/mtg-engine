use crate::ids::THUNDEROUS_DEBUT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Thunderous Debut: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// Look at the top twenty cards of your library. You may reveal up to two creature cards from among them. If this spell was bargained, put the revealed cards onto the battlefield. Otherwise, put the revealed cards into your hand. Then shuffle.
pub fn card() -> CardDefinition {
    let choose = |destination: CardDestination| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibrary(20),
        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
        min: 0,
        max: 2,
        destination,
        rest: RestDestination::ShuffleLibrary,
        together: vec![],
    };
    CardDefinition::sorcery(THUNDEROUS_DEBUT, "Thunderous Debut", "{6}{G}{G}")
        .with_ability(Ability::bargain())
        .spell(
            vec![],
            Effect::if_else(
                Condition::bargained(),
                choose(CardDestination::Battlefield),
                choose(CardDestination::Hand),
            ),
        )
}
