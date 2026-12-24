use crate::ids::SERPENTINE_BASILISK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Serpentine Basilisk: Whenever this creature deals combat damage to a creature, destroy that creature at end of combat.
// Morph {1}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERPENTINE_BASILISK,
        "Serpentine Basilisk",
        "{2}{G}{G}",
        &["Basilisk"],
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
            Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering)),
        )
        .with_text("Whenever this creature deals combat damage to a creature, destroy that creature at end of combat."),
    )
    .with_ability(Ability::morph("{1}{G}{G}"))
}
