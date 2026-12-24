use crate::helpers::*;
use crate::ids::PRINCESS_IRULAN_CORRINO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Princess Irulan Corrino: Whenever you draw your second card each turn, you gain 2 life.
// Whenever an opponent draws their second card each turn, they lose 2 life.
// {T}: You and target opponent each draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRINCESS_IRULAN_CORRINO,
        "Princess Irulan Corrino",
        "{1}{W}{U}{B}",
        &["Human", "Noble", "Advisor"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever you draw your second card each turn, you gain 2 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::Opponent, Some(2)),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Triggering,
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever an opponent draws their second card each turn, they lose 2 life."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("{T}: You and target opponent each draw two cards."),
    )
}
