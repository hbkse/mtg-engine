use crate::helpers::*;
use crate::ids::ENTROPIC_SPECTER;
use mtg_engine_core::ability::{
    Ability, DamageRecipient, EnterChoiceKind, Keyword, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Entropic Specter: Flying
// As this creature enters, choose an opponent.
// Entropic Specter's power and toughness are each equal to the number of cards in the chosen player's hand.
// Whenever this creature deals damage to a player, that player discards a card.
pub fn card() -> CardDefinition {
    let hand = || count(ObjectFilter::card_in_hand().controlled_by(ControllerFilter::ChosenPlayer));
    CardDefinition::creature(
        ENTROPIC_SPECTER,
        "Entropic Specter",
        "{3}{B}{B}",
        &["Specter", "Spirit"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: hand(),
            toughness: hand(),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::Discard {
                player: PlayerRef::Triggering,
                count: Some(Amount::Fixed(1)),
            },
        )
        .with_text("Whenever this creature deals damage to a player, that player discards a card."),
    )
}
