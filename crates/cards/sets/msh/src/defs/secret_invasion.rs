use crate::ids::SECRET_INVASION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Secret Invasion: Enchant creature you control
// When this Aura enters, exile up to one target creature other than enchanted creature until this Aura leaves the battlefield. Enchanted creature becomes a copy of that creature until this Aura leaves the battlefield.
// Enchanted creature has ward {2}.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SECRET_INVASION,
        "Secret Invasion",
        "{1}{U}{U}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().except(ObjectFilter::attached())).optional()],
            Effect::seq(vec![
                // Rule 610.3: back when this Aura leaves the battlefield.
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                }.named("exiled"),
                // Rules 707.4 / 608.2h / 611.2b: a copy of that creature as it
                // last existed on the battlefield, for as long as this Aura
                // is there.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::SourceRemainsOnBattlefield,
                    effect: Box::new(Effect::BecomeCopy {
                        what: Objects::Attached,
                        of: Objects::named("exiled"),
                        except: Default::default(),
                        keep_this_ability: false,
                        until_end_of_turn: true,
                    }),
                },
            ]),
        )
        .with_text("When this Aura enters, exile up to one target creature other than enchanted creature until this Aura leaves the battlefield. Enchanted creature becomes a copy of that creature until this Aura leaves the battlefield."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ward("{2}", 0)),
    }))
}
