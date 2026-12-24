use crate::helpers::*;
use crate::ids::MIKOKORO_CENTER_OF_THE_SEA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::ManaType::Colorless;

// Mikokoro, Center of the Sea: {T}: Add {C}.
// {2}, {T}: Each player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(MIKOKORO_CENTER_OF_THE_SEA, "Mikokoro, Center of the Sea")
        .legendary()
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::DrawCards {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Fixed(1),
                    }),
                },
            )
            .with_text("{2}, {T}: Each player draws a card."),
        )
}
