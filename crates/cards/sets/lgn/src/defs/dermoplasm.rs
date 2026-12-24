use crate::ids::DERMOPLASM;
use mtg_engine_core::ability::{Ability, Keyword, KeywordAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Dermoplasm: Flying
// Morph {2}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, you may put a creature card with a morph ability from your hand onto the battlefield face up. If you do, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DERMOPLASM, "Dermoplasm", "{2}{U}", &["Shapeshifter"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::morph("{2}{U}{U}"))
        .with_ability(
            Ability::triggered(
                Trigger::turned_face_up(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand()
                            .with_type(CardType::Creature)
                            .with_keyword_ability(KeywordAbility::Morph, true),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("taken"),
                            n: 1,
                        },
                        Effect::ReturnToHand(Objects::This),
                    ),
                ]),
            )
            .with_text("When this creature is turned face up, you may put a creature card with a morph ability from your hand onto the battlefield face up. If you do, return this creature to its owner's hand."),
        )
}
