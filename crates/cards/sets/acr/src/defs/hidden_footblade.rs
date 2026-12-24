use crate::ids::HIDDEN_FOOTBLADE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, That};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hidden Footblade: Flash
// When this Equipment enters, attach it to target creature you control. That creature gains first strike until end of turn.
// Equipped creature gets +1/+0 and has haste.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HIDDEN_FOOTBLADE, "Hidden Footblade", "{R}", "{2}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::Target(0),
                    },
                    Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
                ]),
            )
            .with_text("When this Equipment enters, attach it to target creature you control. That creature gains first strike until end of turn."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
}
