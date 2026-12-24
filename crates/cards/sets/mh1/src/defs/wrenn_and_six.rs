use crate::helpers::*;
use crate::ids::WRENN_AND_SIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wrenn and Six: +1: Return up to one target land card from your graveyard to your hand.
// −1: Wrenn and Six deals 1 damage to any target.
// −7: You get an emblem with "Instant and sorcery cards in your graveyard have retrace." (You may cast instant and sorcery cards from your graveyard by discarding a land card in addition to paying their other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(WRENN_AND_SIX, "Wrenn and Six", "{R}{G}", "Wrenn", 3)
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().with_type(CardType::Land))
                    .optional(),
            ],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("+1: Return up to one target land card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::loyalty(-1, vec![TargetSpec::any_target()], Effect::damage(1, 0))
            .with_text("−1: Wrenn and Six deals 1 damage to any target."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![have(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .any_type(&[CardType::Instant, CardType::Sorcery]),
                    Ability::retrace(),
                )],
            },
        )
        .with_text("−7: You get an emblem with \"Instant and sorcery cards in your graveyard have retrace.\""),
    )
}
