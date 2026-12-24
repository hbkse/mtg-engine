use crate::ids::QUEEN_OF_ICE_RAGE_OF_WINTER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Queen of Ice: Whenever this creature deals combat damage to a creature, tap that creature. It doesn't untap during its controller's next untap step.
// // Rage of Winter: Tap target creature. It doesn't untap during its controller's next untap step. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUEEN_OF_ICE_RAGE_OF_WINTER,
        "Queen of Ice",
        "{2}{U}",
        &["Human", "Noble", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Creature,
            ),
            vec![],
            Effect::seq(vec![
                Effect::Tap(Objects::Triggering),
                Effect::doesnt_untap_during_next_untap_step(Objects::Triggering, None),
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a creature, tap that creature. It doesn't untap during its controller's next untap step."),
    )
    .with_adventure(
        CardDefinition::sorcery(QUEEN_OF_ICE_RAGE_OF_WINTER, "Rage of Winter", "{1}{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                ]),
            ),
    )
}
