use crate::ids::TWIN_BLADES;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Twin Blades: Flash
// When this Equipment enters, attach it to target creature you control. That creature gains double strike until end of turn.
// Equipped creature gets +1/+1.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(TWIN_BLADES, "Twin Blades", "{2}{R}", "{2}")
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
                    Effect::gain_keyword(Objects::Target(0), DoubleStrike),
                ]),
            )
            .with_text("When this Equipment enters, attach it to target creature you control. That creature gains double strike until end of turn."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
