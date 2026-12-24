use crate::ids::MIRROR_SHIELD;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mirror Shield: Equipped creature gets +0/+2 and has hexproof and "Whenever a creature with deathtouch blocks or becomes blocked by this creature, destroy that creature."
// Equip {2}
pub fn card() -> CardDefinition {
    let deathtouch = || ObjectFilter::creature().with_keyword(Keyword::Deathtouch);
    CardDefinition::equipment(MIRROR_SHIELD, "Mirror Shield", "{2}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Hexproof))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::AnyOf(vec![
                        Trigger::Blocks {
                            what: ObjectFilter::attached_self(),
                            each_creature: true,
                            blocked: Some(deathtouch()),
                        },
                        Trigger::BecomesBlocked {
                            what: ObjectFilter::attached_self(),
                            each_creature: true,
                            by: Some(deathtouch()),
                        },
                    ]),
                    vec![],
                    Effect::Destroy(Objects::Triggering),
                )
                .with_text("Whenever a creature with deathtouch blocks or becomes blocked by this creature, destroy that creature."),
            ),
        }))
}
