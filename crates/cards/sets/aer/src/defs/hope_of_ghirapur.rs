use crate::helpers::*;
use crate::ids::HOPE_OF_GHIRAPUR;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hope of Ghirapur: Flying
// Sacrifice Hope of Ghirapur: Until your next turn, target player who was dealt combat damage by Hope of Ghirapur this turn can't cast noncreature spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOPE_OF_GHIRAPUR,
        "Hope of Ghirapur",
        "{1}",
        &["Thopter"],
        1,
        1,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::with_filter(TargetFilter::Player(
                ControllerFilter::DealtCombatDamageBySource,
            ))],
            Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                PlayerRef::Target(0),
                StaticAbility::CantCast {
                    spells: noncreature_spell(),
                    casters: Who::You,
                },
            ))),
        )
        .with_text("Sacrifice Hope of Ghirapur: Until your next turn, target player who was dealt combat damage by Hope of Ghirapur this turn can't cast noncreature spells."),
    )
}
