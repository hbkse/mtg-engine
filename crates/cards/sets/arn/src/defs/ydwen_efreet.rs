use crate::ids::YDWEN_EFREET;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ydwen Efreet: Whenever this creature blocks, flip a coin. If you lose the flip, remove this creature from combat and it can't block this turn. Creatures it was blocking that had become blocked by only this creature this combat become unblocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(YDWEN_EFREET, "Ydwen Efreet", "{R}{R}{R}", &["Efreet"], 3, 6)
        .with_ability(
            Ability::triggered(
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
                vec![],
                Effect::flip_coin(
                    None,
                    Some(Effect::seq(vec![
                        Effect::RemoveFromCombatAndUnblock(Objects::This),
                        Effect::restrict(Objects::This, Restriction::CantBlock),
                    ])),
                ),
            )
            .with_text("Whenever this creature blocks, flip a coin. If you lose the flip, remove this creature from combat and it can't block this turn. Creatures it was blocking that had become blocked by only this creature this combat become unblocked."),
        )
}
