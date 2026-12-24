use crate::ids::XANTID_SWARM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Xantid Swarm: Flying
// Whenever this creature attacks, defending player can't cast spells this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(XANTID_SWARM, "Xantid Swarm", "{G}", &["Insect"], 0, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::player_gets(
                    PlayerRef::DefendingPlayer,
                    StaticAbility::CantCast {
                        spells: ObjectFilter::spell(),
                        casters: Who::You,
                    },
                ),
            )
            .with_text(
                "Whenever this creature attacks, defending player can't cast spells this turn.",
            ),
        )
}
