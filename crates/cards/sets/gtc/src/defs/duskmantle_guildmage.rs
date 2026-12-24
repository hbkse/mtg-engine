use crate::helpers::*;
use crate::ids::DUSKMANTLE_GUILDMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Duskmantle Guildmage: {1}{U}{B}: Whenever a card is put into an opponent's graveyard from anywhere this turn, that player loses 1 life.
// {2}{U}{B}: Target player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUSKMANTLE_GUILDMAGE,
        "Duskmantle Guildmage",
        "{U}{B}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}{B}")],
            vec![],
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::put_into_graveyard_from(
                    ObjectFilter::card_in_graveyard()
                        .owned_by(ControllerFilter::Opponent)
                        .token(false),
                    FilterZone::Any,
                ))),
                // Its owner is "that player".
                lose(1, PlayerRef::OwnerOf(That::Triggering)),
            ),
        )
        .with_text("{1}{U}{B}: Whenever a card is put into an opponent's graveyard from anywhere this turn, that player loses 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{B}")],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_text("{2}{U}{B}: Target player mills two cards."),
    )
}
