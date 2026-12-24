use crate::helpers::{mana, tap_and_stun};
use crate::ids::ZYGON_INFILTRATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zygon Infiltrator: Body-print — {2}{U}: Tap another target creature and put a stun counter on it. This creature becomes a copy of that creature for as long as that creature remains tapped. Activate only as a sorcery. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZYGON_INFILTRATOR, "Zygon Infiltrator", "{2}{U}", &["Alien", "Shapeshifter", "Soldier"], 3, 2).with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}{U}")],
            vec![TargetSpec::creature().other()],
            Effect::seq(vec![
                tap_and_stun(Objects::Target(0)),
                // Rule 611.2b: never begins if it isn't tapped, and over once
                // it untaps or leaves.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().tapped(true),
                    },
                    effect: Box::new(Effect::BecomeCopy {
                        what: Objects::This,
                        of: Objects::Target(0),
                        except: Default::default(),
                        keep_this_ability: false,
                        until_end_of_turn: true,
                    }),
                },
            ]),
        )
        .with_text("Body-print — {2}{U}: Tap another target creature and put a stun counter on it. This creature becomes a copy of that creature for as long as that creature remains tapped. Activate only as a sorcery."),
    )
}
