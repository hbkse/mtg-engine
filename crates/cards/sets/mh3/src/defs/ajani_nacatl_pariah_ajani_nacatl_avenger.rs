use crate::helpers::*;
use crate::ids::AJANI_NACATL_PARIAH_AJANI_NACATL_AVENGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ajani, Nacatl Pariah: When Ajani enters, create a 2/1 white Cat Warrior creature token.
// Whenever one or more other Cats you control die, you may exile Ajani, then return him to the battlefield transformed under his owner's control.
// // Ajani, Nacatl Avenger: +2: Put a +1/+1 counter on each Cat you control.
// 0: Create a 2/1 white Cat Warrior creature token. When you do, if you control a red permanent other than Ajani, he deals damage equal to the number of creatures you control to any target.
// −4: Each opponent chooses an artifact, a creature, an enchantment, and a planeswalker from among the nonland permanents they control, then sacrifices the rest.
pub fn card() -> CardDefinition {
    let cats = || ObjectFilter::permanent().subtype("Cat").you_control();
    let cat_warrior = || Effect::create_tokens(token("mh3", token_ids::CAT_WARRIOR_2_1_WHITE), 1);
    let another_red_permanent =
        || you_control_one(ObjectFilter::permanent().color(Color::Red).other());
    // One choice per type, all joining the chosen set (a permanent of several
    // types may be chosen for each of them: ruling).
    let choose = |ty: CardType| Effect::ChooseObjects {
        chooser: PlayerRef::ThatPlayer,
        filter: nonland_permanent()
            .with_type(ty)
            .controlled_by_that_player(),
        count: Amount::Fixed(1),
        add_to_chosen: true,
        per_type: false,
        up_to: false,
        together: vec![],
    };
    CardDefinition::creature(
        AJANI_NACATL_PARIAH_AJANI_NACATL_AVENGER,
        "Ajani, Nacatl Pariah",
        "{1}{W}",
        &["Cat", "Warrior"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(cat_warrior())
            .with_text("When Ajani enters, create a 2/1 white Cat Warrior creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::dies(cats().other())),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    // Rule 400.7: this very permanent, not a card he became.
                    Effect::exile(Objects::Matching(ObjectFilter::attached_self()))
                        .named("exiled"),
                    Effect::put_onto_battlefield_transformed(
                        Objects::named("exiled"),
                        PlayerRef::OwnerOfThis,
                        None,
                    ),
                ])),
            },
        )
        .with_text("Whenever one or more other Cats you control die, you may exile Ajani, then return him to the battlefield transformed under his owner's control."),
    )
    .with_back_face(
        CardDefinition::planeswalker(
            AJANI_NACATL_PARIAH_AJANI_NACATL_AVENGER,
            "Ajani, Nacatl Avenger",
            "",
            "Ajani",
            3,
        )
        .legendary()
        // Rule 204: its color indicator.
        .with_color_indicator(&[Color::Red, Color::White])
        .with_ability(
            Ability::loyalty(2, vec![], plus_one_counter_on(Objects::Matching(cats())))
                .with_text("+2: Put a +1/+1 counter on each Cat you control."),
        )
        .with_ability(
            Ability::loyalty(
                0,
                vec![],
                Effect::seq(vec![
                    cat_warrior().named("created"),
                    // Rules 603.12, 603.4: a reflexive trigger with an
                    // intervening "if", checked as it triggers and as it
                    // resolves; 603.12a: once for each Cat Warrior created,
                    // and none for other tokens made instead (ruling).
                    Effect::ForEachObject {
                        what: Objects::Matching(
                            ObjectFilter::permanent()
                                .among(Objects::named("created"))
                                .named("Cat Warrior Token"),
                        ),
                        effect: Box::new(Effect::when(
                            another_red_permanent(),
                            Effect::ReflexiveTrigger {
                                targets: vec![TargetSpec::any_target()],
                                effect: Box::new(Effect::when(
                                    another_red_permanent(),
                                    Effect::DealDamage {
                                        from: Objects::This,
                                        to: DamageTo::Target(0),
                                        amount: count(creatures_you_control()),
                                    },
                                )),
                            },
                        )),
                    },
                ]),
            )
            .with_text("0: Create a 2/1 white Cat Warrior creature token. When you do, if you control a red permanent other than Ajani, he deals damage equal to the number of creatures you control to any target."),
        )
        .with_ability(
            Ability::loyalty(
                -4,
                vec![],
                Effect::seq(vec![
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::seq(vec![
                            choose(CardType::Artifact),
                            choose(CardType::Creature),
                            choose(CardType::Enchantment),
                            choose(CardType::Planeswalker),
                        ])),
                    }
                    .named("chosen"),
                    Effect::sacrifice_by(
                        Objects::Matching(
                            nonland_permanent().other_than(Objects::named("chosen")),
                        ),
                        PlayerRef::EachOpponent,
                    ),
                ]),
            )
            .with_text("−4: Each opponent chooses an artifact, a creature, an enchantment, and a planeswalker from among the nonland permanents they control, then sacrifices the rest."),
        ),
    )
}
