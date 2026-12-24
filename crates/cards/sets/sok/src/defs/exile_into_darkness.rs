use crate::helpers::*;
use crate::ids::EXILE_INTO_DARKNESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Exile into Darkness: Target player sacrifices a creature of their choice with mana value 3 or less.
// At the beginning of your upkeep, if you have more cards in hand than each opponent, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXILE_INTO_DARKNESS, "Exile into Darkness", "{4}{B}")
        .spell(
            vec![TargetSpec::player()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature().max_mana_value(3),
                count: Amount::Fixed(1),
            },
        )
        .with_ability(returns_with_more_cards_in_hand())
}
