use crate::ids::MERCURIAL_KITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mercurial Kite: Flying
// Whenever this creature deals combat damage to a creature, tap that creature. That creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MERCURIAL_KITE, "Mercurial Kite", "{3}{U}", &["Bird"], 2, 2)
        .with_keywords(&[Keyword::Flying])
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
            .with_text("Whenever this creature deals combat damage to a creature, tap that creature. That creature doesn't untap during its controller's next untap step."),
        )
}
