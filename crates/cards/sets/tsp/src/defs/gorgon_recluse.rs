use crate::ids::GORGON_RECLUSE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Gorgon Recluse: Whenever this creature blocks or becomes blocked by a nonblack creature, destroy that creature at end of combat.
// Madness {B}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    let nonblack = || ObjectFilter::creature().not_color(Color::Black);
    CardDefinition::creature(
        GORGON_RECLUSE,
        "Gorgon Recluse",
        "{3}{B}{B}",
        &["Gorgon"],
        2,
        4,
    )
    .with_ability(Ability::madness("{B}{B}"))
    .with_ability(
        // It's destroyed even if it turns black.
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: Some(nonblack()),
                },
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    by: Some(nonblack()),
                },
            ]),
            vec![],
            Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering)),
        )
        .with_text("Whenever this creature blocks or becomes blocked by a nonblack creature, destroy that creature at end of combat."),
    )
}
