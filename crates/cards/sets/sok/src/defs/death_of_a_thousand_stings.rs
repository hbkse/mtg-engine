use crate::helpers::*;
use crate::ids::DEATH_OF_A_THOUSAND_STINGS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Death of a Thousand Stings: Target player loses 1 life and you gain 1 life.
// At the beginning of your upkeep, if you have more cards in hand than each opponent, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        DEATH_OF_A_THOUSAND_STINGS,
        "Death of a Thousand Stings",
        "{4}{B}",
    )
    .with_subtypes(&["Arcane"])
    .spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
    )
    .with_ability(returns_with_more_cards_in_hand())
}
