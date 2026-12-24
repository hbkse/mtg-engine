use crate::ids::RUIN_RAT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ruin Rat: Deathtouch
// When this creature dies, exile target card from an opponent's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUIN_RAT, "Ruin Rat", "{1}{B}", &["Rat"], 1, 1)
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached_self()),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
                )],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("When this creature dies, exile target card from an opponent's graveyard."),
        )
}
