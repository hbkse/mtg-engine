use crate::helpers::*;
use crate::ids::GEIER_REACH_SANITARIUM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Geier Reach Sanitarium: {T}: Add {C}.
// {2}, {T}: Each player draws a card, then discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(GEIER_REACH_SANITARIUM, "Geier Reach Sanitarium")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::EachPlayer,
                        count: Amount::Fixed(1),
                    },
                    discard_for(1, PlayerRef::EachPlayer),
                ]),
            )
            .with_text("{2}, {T}: Each player draws a card, then discards a card."),
        )
}
