use crate::helpers::*;
use crate::ids::HERALD_OF_LESHRAC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Herald of Leshrac: Flying
// Cumulative upkeep—Gain control of a land you don't control. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// This creature gets +1/+1 for each land you control but don't own.
// When this creature leaves the battlefield, each player gains control of each land they own that you control.
pub fn card() -> CardDefinition {
    let not_yours = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .except(ObjectFilter::permanent().you_control())
    };
    // Rule 118.3: a different land for each age counter, so as many lands
    // you don't control as age counters; each is chosen as it's paid.
    let each = Effect::seq(vec![
        Effect::ChooseObjects {
            chooser: PlayerRef::Controller,
            filter: not_yours(),
            count: Amount::Fixed(1),
            add_to_chosen: false,
            per_type: false,
            up_to: false,
            together: vec![],
        }
        .named("chosen"),
        Effect::GainControl {
            what: Objects::named("chosen"),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    ]);
    let borrowed = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control()
                .except(ObjectFilter::permanent().you_own()),
        )
    };
    CardDefinition::creature(
        HERALD_OF_LESHRAC,
        "Herald of Leshrac",
        "{6}{B}",
        &["Avatar"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::cumulative_upkeep_with(
        ResolutionCost::Perform {
            effect: Box::new(each),
            payable: Some(Condition::AmountAtLeast {
                amount: Amount::Minus(Box::new(count(not_yours())), Box::new(Amount::age_counters())),
                n: 0,
            }),
        },
        "Cumulative upkeep—Gain control of a land you don't control.",
    ))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: borrowed(),
        toughness: borrowed(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::GainControl {
                    what: Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control()
                            .owned_by(ControllerFilter::ThatPlayer),
                    ),
                    player: PlayerRef::ThatPlayer,
                    until_end_of_turn: false,
                }),
            },
        )
        .with_text("When this creature leaves the battlefield, each player gains control of each land they own that you control."),
    )
}
