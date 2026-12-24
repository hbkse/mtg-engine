use crate::ids::PHANTOM_BLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Phantom Blade: When this Equipment enters, attach it to up to one target creature you control. Destroy up to one other target creature.
// Equipped creature gets +1/+1 and has menace. (It can't be blocked except by two or more creatures.)
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(PHANTOM_BLADE, "Phantom Blade", "{4}{B}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    TargetSpec::creature().you_control().optional(),
                    TargetSpec::creature().different_from_target(0).optional(),
                ],
                Effect::seq(vec![
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::Target(0),
                    },
                    Effect::Destroy(Objects::Target(1)),
                ]),
            )
            .with_text("When this Equipment enters, attach it to up to one target creature you control. Destroy up to one other target creature."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Menace))
}
