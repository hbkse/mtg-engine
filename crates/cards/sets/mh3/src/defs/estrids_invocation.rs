use crate::ids::ESTRIDS_INVOCATION;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Estrid's Invocation: You may have this enchantment enter as a copy of an enchantment you control, except it has "At the beginning of your upkeep, you may exile this enchantment. If you do, return it to the battlefield under its owner's control."
pub fn card() -> CardDefinition {
    let blink = Ability::triggered(
        Trigger::your_upkeep(),
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                // Only from the battlefield: gone in response, it isn't
                // exiled and doesn't return (400.7).
                Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ])),
        },
    )
    .with_text("At the beginning of your upkeep, you may exile this enchantment. If you do, return it to the battlefield under its owner's control.");
    // Rules 707.9a / 614.1c.
    CardDefinition::enchantment(ESTRIDS_INVOCATION, "Estrid's Invocation", "{2}{U}").with_ability(
        Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .you_control(),
            except: CopyExceptions {
                add_abilities: vec![blink],
                ..Default::default()
            },
            then: None,
        }),
    )
}
