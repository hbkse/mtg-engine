use crate::helpers::{clue_draw, mana};
use crate::ids::WRENCH;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wrench: Equipped creature gets +1/+1 and has vigilance and "{3}, {T}: Tap target creature."
// {2}, Sacrifice this Equipment: Draw a card.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WRENCH, "Wrench", "{W}", "{2}")
        .with_subtypes(&["Clue", "Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{3}"), Cost::Tap],
                    vec![TargetSpec::creature()],
                    Effect::Tap(Objects::Target(0)),
                )
                .with_text("{3}, {T}: Tap target creature."),
            ),
        }))
        .with_ability(clue_draw("Equipment"))
}
