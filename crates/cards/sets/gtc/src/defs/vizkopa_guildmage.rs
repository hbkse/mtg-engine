use crate::helpers::*;
use crate::ids::VIZKOPA_GUILDMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Vizkopa Guildmage: {1}{W}{B}: Target creature gains lifelink until end of turn.
// {1}{W}{B}: Whenever you gain life this turn, each opponent loses that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIZKOPA_GUILDMAGE,
        "Vizkopa Guildmage",
        "{W}{B}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}{B}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
        )
        .with_text("{1}{W}{B}: Target creature gains lifelink until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}{B}")],
            vec![],
            // Rule 603.7b: each resolution creates its own delayed trigger.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::gains_life(Who::You, false))),
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::EventAmount,
                },
            ),
        )
        .with_text(
            "{1}{W}{B}: Whenever you gain life this turn, each opponent loses that much life.",
        ),
    )
}
