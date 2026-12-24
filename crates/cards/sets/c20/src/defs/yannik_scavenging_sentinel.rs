use crate::helpers::*;
use crate::ids::YANNIK_SCAVENGING_SENTINEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Yannik, Scavenging Sentinel: Partner with Nikara, Lair Scavenger
// Vigilance
// When Yannik enters, exile another creature you control until Yannik leaves the battlefield. When you do, distribute X +1/+1 counters among any number of target creatures, where X is the exiled creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YANNIK_SCAVENGING_SENTINEL,
        "Yannik, Scavenging Sentinel",
        "{2}{G}{W}",
        &["Hyena", "Beast"],
        3,
        3,
    )
    .legendary()
    .partner_with("Nikara, Lair Scavenger")
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                // Not a target (ruling): chosen as this resolves.
                Effect::choose_objects(
                    PlayerRef::Controller,
                    creatures_you_control().other(),
                    1,
                )
                .named("chosen"),
                Effect::Exile {
                    what: Objects::named("chosen"),
                    until_source_leaves: true,
                }
                .named("exiled"),
                // Rule 603.12: a reflexive trigger, only if a creature was
                // exiled; 601.2d / 603.3d: the division is announced with
                // its targets.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exiled"),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::creature().divided_amount(Amount::Quantity {
                            // As it last existed on the battlefield (ruling).
                            of: Objects::named("exiled"),
                            what: Quantity::Power,
                        })],
                        effect: Box::new(Effect::PutCounters {
                            on: Objects::EachTarget,
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Listings,
                        }),
                    },
                ),
            ]),
        )
        .with_text("When Yannik enters, exile another creature you control until Yannik leaves the battlefield. When you do, distribute X +1/+1 counters among any number of target creatures, where X is the exiled creature's power."),
    )
}
