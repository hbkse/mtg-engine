use crate::ids::GISA_AND_GERALF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gisa and Geralf: When Gisa and Geralf enters, mill four cards.
// Once during each of your turns, you may cast a Zombie creature spell from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GISA_AND_GERALF,
        "Gisa and Geralf",
        "{2}{U}{B}",
        &["Human", "Wizard"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(4),
        })
        .with_text("When Gisa and Geralf enters, mill four cards."),
    )
    // Rule 601.3: once during each of your turns.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_own()
            .with_type(CardType::Creature)
            .subtype("Zombie"),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
