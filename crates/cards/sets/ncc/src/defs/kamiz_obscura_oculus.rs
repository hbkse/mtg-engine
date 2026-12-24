use crate::helpers::*;
use crate::ids::KAMIZ_OBSCURA_OCULUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kamiz, Obscura Oculus: Whenever you attack, target attacking creature can't be blocked this turn. It connives. Then choose another attacking creature with lesser power. That creature gains double strike until end of turn. (To have a creature connive, draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAMIZ_OBSCURA_OCULUS, "Kamiz, Obscura Oculus", "{1}{W}{U}{B}", &["Octopus", "Rogue"], 2, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                Effect::seq(vec![
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                    Effect::Connive {
                        what: Objects::Target(0),
                        count: Amount::Fixed(1),
                    },
                    // Rule 608.2h: compared with its power now, the counter
                    // from conniving included.
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::creature()
                            .attacking()
                            .other_than_target(0)
                            .max_power_amount(Amount::Plus(
                                Box::new(Amount::Quantity {
                                    of: Objects::Target(0),
                                    what: Quantity::Power,
                                }),
                                -1,
                            )),
                        1,
                    )
                    .named("chosen"),
                    Effect::gain_keyword(Objects::named("chosen"), Keyword::DoubleStrike),
                ]),
            )
            .with_text("Whenever you attack, target attacking creature can't be blocked this turn. It connives. Then choose another attacking creature with lesser power. That creature gains double strike until end of turn."),
        )
}
