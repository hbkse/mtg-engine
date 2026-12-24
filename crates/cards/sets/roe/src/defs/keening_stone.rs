use crate::helpers::*;
use crate::ids::KEENING_STONE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Keening Stone: {5}, {T}: Target player mills X cards, where X is the number of cards in that player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KEENING_STONE, "Keening Stone", "{6}").with_ability(
        Ability::activated(
            vec![mana("{5}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: count(ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0))),
            },
        )
        .with_text("{5}, {T}: Target player mills X cards, where X is the number of cards in that player's graveyard."),
    )
}
