use crate::helpers::*;
use crate::ids::THUNDERWAVE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thunderwave: Roll a d20.
// 1—9 | Thunderwave deals 3 damage to each creature.
// 10—19 | You may choose a creature. Thunderwave deals 3 damage to each creature not chosen this way.
// 20 | Thunderwave deals 6 damage to each creature your opponents control.
pub fn card() -> CardDefinition {
    let deals = |amount: i32, to: ObjectFilter| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Each(to),
        amount: Amount::Fixed(amount),
    };
    CardDefinition::sorcery(THUNDERWAVE, "Thunderwave", "{2}{R}{R}").spell(
        vec![],
        Effect::roll_die(
            20,
            vec![
                (1, 9, deals(3, ObjectFilter::creature())),
                (
                    10,
                    19,
                    Effect::seq(vec![
                        // Rule 608.2d: any creature, or none.
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Controller,
                            filter: ObjectFilter::creature(),
                            count: Amount::Fixed(1),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: true,
                            together: vec![],
                        }
                        .named("spared"),
                        deals(
                            3,
                            ObjectFilter::creature().other_than(Objects::named("spared")),
                        ),
                    ]),
                ),
                (20, 20, deals(6, opponents_creatures())),
            ],
        ),
    )
}
