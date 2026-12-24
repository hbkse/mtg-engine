use crate::helpers::*;
use crate::ids::CODEX_SHREDDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Codex Shredder: {T}: Target player mills a card. (They put the top card of their library into their graveyard.)
// {5}, {T}, Sacrifice this artifact: Return target card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CODEX_SHREDDER, "Codex Shredder", "{1}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{T}: Target player mills a card. (They put the top card of their library into their graveyard.)"),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_own(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{5}, {T}, Sacrifice this artifact: Return target card from your graveyard to your hand."),
        )
}
