use crate::helpers::*;
use crate::ids::GOBHOBBLER_RATS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gobhobbler Rats: Hellbent — As long as you have no cards in hand, this creature gets +1/+0 and has "{B}: Regenerate this creature." (The next time it would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBHOBBLER_RATS, "Gobhobbler Rats", "{B}{R}", &["Rat"], 2, 2)
        .with_ability(Ability::as_long_as(
            hellbent(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        ))
        .with_ability(Ability::as_long_as(
            hellbent(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::activated(
                        vec![mana("{B}")],
                        vec![],
                        Effect::regenerate(Objects::This),
                    )
                    .with_text("{B}: Regenerate this creature."),
                ),
            },
        ))
}
