use crate::ids::MAGITEK_SCYTHE;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Magitek Scythe: A Test of Your Reflexes! — When this Equipment enters, you may attach it to target creature you control. If you do, that creature gains first strike until end of turn and must be blocked this turn if able.
// Equipped creature gets +2/+1.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MAGITEK_SCYTHE, "Magitek Scythe", "{4}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                // "You may [effect] target X" is a required target plus
                // Optional; "if you do" checks the attach happened.
                Effect::seq(vec![
                    Effect::Optional {
                        effect: Box::new(Effect::Attach {
                            what: Objects::This,
                            to: Objects::Target(0),
                        }),
                    },
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::creature()
                                .has_attached(ObjectFilter::attached_self()),
                        },
                        Effect::seq(vec![
                            Effect::gain_keyword(Objects::Target(0), FirstStrike),
                            Effect::restrict(
                                Objects::Target(0),
                                Restriction::must_be_blocked_if_able(),
                            ),
                        ]),
                    ),
                ]),
            )
            .with_text("A Test of Your Reflexes! — When this Equipment enters, you may attach it to target creature you control. If you do, that creature gains first strike until end of turn and must be blocked this turn if able."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
}
