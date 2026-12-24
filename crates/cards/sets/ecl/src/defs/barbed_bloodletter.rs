use crate::ids::BARBED_BLOODLETTER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Barbed Bloodletter: Flash
// When this Equipment enters, attach it to target creature you control. That creature gains wither until end of turn. (It deals damage to creatures in the form of -1/-1 counters.)
// Equipped creature gets +1/+2.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BARBED_BLOODLETTER, "Barbed Bloodletter", "{1}{B}", "{2}")
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::Target(0),
                    },
                    Effect::gain_keyword(Objects::Target(0), Wither),
                ]),
            )
            .with_text("When this Equipment enters, attach it to target creature you control. That creature gains wither until end of turn."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
}
