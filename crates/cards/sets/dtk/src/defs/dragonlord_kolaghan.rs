use crate::helpers::*;
use crate::ids::DRAGONLORD_KOLAGHAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dragonlord Kolaghan: Flying, haste
// Other creatures you control have haste.
// Whenever an opponent casts a creature or planeswalker spell with the same name as a card in their graveyard, that player loses 10 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRAGONLORD_KOLAGHAN, "Dragonlord Kolaghan", "{4}{B}{R}", &["Elder", "Dragon"], 6, 5)
    .legendary().with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other(),
        ability: Box::new(Ability::Keyword(Keyword::Haste)),
    }))
    .with_ability(
        Ability::triggered(
            // Rule 201.2c: a spell with no name shares none.
            Trigger::casts(
                Who::Opponent,
                ObjectFilter::spell().face_down(false).any_type(&[CardType::Creature, CardType::Planeswalker]).with(Predicate::Not(Box::new(Predicate::DifferentNameFrom(
                    Box::new(ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent)),
                )))),
            ),
            vec![],
            Effect::LoseLife { player: PlayerRef::Triggering, amount: Amount::Fixed(10) },
        )
        .with_text("Whenever an opponent casts a creature or planeswalker spell with the same name as a card in their graveyard, that player loses 10 life."),
    )
}
