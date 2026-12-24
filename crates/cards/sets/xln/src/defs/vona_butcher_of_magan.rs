use crate::helpers::*;
use crate::ids::VONA_BUTCHER_OF_MAGAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vona, Butcher of Magan: Vigilance, lifelink
// {T}, Pay 7 life: Destroy target nonland permanent. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VONA_BUTCHER_OF_MAGAN,
        "Vona, Butcher of Magan",
        "{3}{W}{B}",
        &["Vampire", "Knight"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Lifelink])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::YourTurn),
            ..ActivatedAbility::new(
                vec![Cost::Tap, Cost::PayLife(7)],
                vec![TargetSpec::object(nonland_permanent())],
                Effect::Destroy(Objects::Target(0)),
            )
        })
        .with_text(
            "{T}, Pay 7 life: Destroy target nonland permanent. Activate only during your turn.",
        ),
    )
}
