use crate::ids::CELESTIAL_ARMOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Celestial Armor: Flash. When this Equipment enters, attach it to target creature you control. That creature gains hexproof and indestructible until end of turn. Equipped creature gets +2/+0 and has flying. Equip {3}{W}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CELESTIAL_ARMOR, "Celestial Armor", "{2}{W}", "{3}{W}")
        .with_keywords(&[Flash])
        .with_ability(Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
                Effect::gain_keyword(Objects::Target(0), Hexproof),
                Effect::gain_keyword(Objects::Target(0), Indestructible),
            ]),
        ).with_text("When this Equipment enters, attach it to target creature you control. That creature gains hexproof and indestructible until end of turn."))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
}
