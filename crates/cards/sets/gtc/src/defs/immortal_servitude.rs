use crate::ids::IMMORTAL_SERVITUDE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Immortal Servitude: Return each creature card with mana value X from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        IMMORTAL_SERVITUDE,
        "Immortal Servitude",
        "{X}{W/B}{W/B}{W/B}",
    )
    .spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .you_own()
                .mana_value_amount(Amount::X),
        )),
    )
}
