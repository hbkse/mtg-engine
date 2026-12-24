use crate::ids::FLAMES_OF_THE_BLOOD_HAND;
use mtg_engine_core::ability::Instead;
use mtg_engine_core::ability::ProposedEvent;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Flames of the Blood Hand: Flames of the Blood Hand deals 4 damage to target player or planeswalker. The damage can't be prevented. If that player or that planeswalker's controller would gain life this turn, that player gains no life instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        FLAMES_OF_THE_BLOOD_HAND,
        "Flames of the Blood Hand",
        "{2}{R}",
    )
    .spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::seq(vec![
            // Rule 615.12.
            Effect::damage_by_cant_be_prevented(Objects::This),
            // Rule 608.2h: whose planeswalker it was, before the damage.
            Effect::damage(4, 0),
            // Rules 614.1a / 119.3: life gained this turn is replaced with none.
            Effect::player_gets(
                PlayerRef::TargetOrItsController(0),
                StaticAbility::Replace {
                    event: ProposedEvent::life_gained(Who::You),
                    instead: Instead::Effect(Box::new(Effect::seq(vec![]))),
                },
            ),
        ]),
    )
}
