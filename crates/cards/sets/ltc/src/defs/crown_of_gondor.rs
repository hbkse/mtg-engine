use crate::helpers::*;
use crate::ids::CROWN_OF_GONDOR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Crown of Gondor: Equipped creature gets +1/+1 for each creature you control.
// When a legendary creature you control enters, if there is no monarch, you become the monarch.
// Equip {4}. This ability costs {3} less to activate if you're the monarch.
pub fn card() -> CardDefinition {
    let equip = Ability::EquipWith(ActivatedAbility {
        sorcery_speed: true,
        costs_less: Some(Amount::IfElse {
            condition: Box::new(Condition::you_are_the_monarch()),
            then: Box::new(Amount::Fixed(3)),
            otherwise: Box::new(Amount::Fixed(0)),
        }),
        text: Some(
            "Equip {4}. This ability costs {3} less to activate if you're the monarch.".into(),
        ),
        ..ActivatedAbility::new(
            vec![mana("{4}")],
            vec![TargetSpec::creature().you_control()],
            Effect::Attach {
                what: Objects::This,
                to: Objects::Target(0),
            },
        )
    });
    CardDefinition::artifact(CROWN_OF_GONDOR, "Crown of Gondor", "{3}").with_subtypes(&["Equipment"]).legendary()
.with_ability(Ability::Static(StaticAbility::ModifyPowerToughness { filter: ObjectFilter::attached(), power: count(creatures_you_control()), toughness: count(creatures_you_control()) }))
.with_ability(Ability::triggered_if(Trigger::enters(creatures_you_control().supertype(Supertype::Legendary)), Condition::no_monarch(), vec![], Effect::become_monarch(PlayerRef::Controller)).with_text("When a legendary creature you control enters, if there is no monarch, you become the monarch."))
.with_ability(equip)
}
