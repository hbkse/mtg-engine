use crate::helpers::*;
use crate::ids::ARCEE_SHARPSHOOTER_ARCEE_ACROBATIC_COUPE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arcee, Sharpshooter: More Than Meets the Eye {R}{W} (You may cast this card converted for {R}{W}.)
// First strike
// {1}, Remove one or more +1/+1 counters from Arcee: It deals that much damage to target creature. Convert Arcee.
// Arcee, Acrobatic Coupe: Living metal (During your turn, this Vehicle is also a creature.)
// Whenever you cast a spell that targets one or more creatures or Vehicles you control, put that many +1/+1 counters on Arcee. Convert Arcee.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCEE_SHARPSHOOTER_ARCEE_ACROBATIC_COUPE,
        "Arcee, Sharpshooter",
        "{1}{R}{W}",
        &["Robot"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::more_than_meets_the_eye("{R}{W}"))
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        // Rules 107.3a / 602.2b: the number removed is announced as it's
        // activated.
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::RemoveXCounters(CounterKind::PlusOnePlusOne),
            ],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                },
                Effect::Convert(Objects::This),
            ]),
        )
        .x_at_least(1)
        .with_text("{1}, Remove one or more +1/+1 counters from Arcee: It deals that much damage to target creature. Convert Arcee."),
    )
    .with_back_face(
        CardDefinition::artifact(
            ARCEE_SHARPSHOOTER_ARCEE_ACROBATIC_COUPE,
            "Arcee, Acrobatic Coupe",
            "",
        )
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(2, 2)
        .with_color_indicator(&[Color::Red, Color::White])
        .with_ability(Ability::living_metal())
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(
                    ObjectFilter::spell().targeting(creature_or_vehicle().you_control()),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: count(
                            creature_or_vehicle()
                                .you_control()
                                .targeted_by(Objects::Triggering),
                        ),
                    },
                    Effect::Convert(Objects::This),
                ]),
            )
            .with_text("Whenever you cast a spell that targets one or more creatures or Vehicles you control, put that many +1/+1 counters on Arcee. Convert Arcee."),
        ),
    )
}
