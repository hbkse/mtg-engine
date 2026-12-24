use crate::ids::ILLVOI_LIGHT_JAMMER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Illvoi Light Jammer: Flash
// When this Equipment enters, attach it to target creature you control. That creature gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
// Equipped creature gets +1/+2.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ILLVOI_LIGHT_JAMMER, "Illvoi Light Jammer", "{1}{U}", "{3}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                Effect::seq(vec![
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::Target(0),
                    },
                    Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
                ]),
            )
            .with_text("When this Equipment enters, attach it to target creature you control. That creature gains hexproof until end of turn."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
}
