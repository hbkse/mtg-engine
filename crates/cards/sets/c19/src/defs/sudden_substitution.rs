use crate::ids::SUDDEN_SUBSTITUTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sudden Substitution: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Exchange control of target noncreature spell and target creature. Then the spell's controller may choose new targets for it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUDDEN_SUBSTITUTION, "Sudden Substitution", "{2}{U}{U}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(
            vec![TargetSpec::noncreature_spell(), TargetSpec::creature()],
            Effect::seq(vec![
                // Rules 701.12a-b: only between two players, both still there.
                Effect::ExchangeControl {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
                // The spell's controller now, whether or not it was
                // exchanged (rule 608.2h and the ruling).
                Effect::ChosenBy {
                    chooser: PlayerRef::ControllerOfTarget(0),
                    effect: Box::new(Effect::ChangeAnyTargetsOfTarget {
                        target: Objects::Target(0),
                    }),
                },
            ]),
        )
}
