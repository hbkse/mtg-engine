use crate::ids::HIDDEN_BLADE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hidden Blade: Flash
// When this Equipment enters, attach it to target creature you control. If that creature is an Assassin, it gains deathtouch until end of turn.
// Equipped creature gets +1/+0 and has first strike.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HIDDEN_BLADE, "Hidden Blade", "{2}", "{2}")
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
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::creature().subtype("Assassin"),
                        },
                        Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                    ),
                ]),
            )
            .with_text("When this Equipment enters, attach it to target creature you control. If that creature is an Assassin, it gains deathtouch until end of turn."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::FirstStrike,
        ))
}
