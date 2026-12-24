use crate::ids::GAIUS_VAN_BAELSAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Gaius van Baelsar: When Gaius van Baelsar enters, choose one —
// • Each player sacrifices a creature token of their choice.
// • Each player sacrifices a nontoken creature of their choice.
// • Each player sacrifices an enchantment of their choice.
pub fn card() -> CardDefinition {
    let each_sacrifices = |filter: ObjectFilter| Effect::PlayerSacrifices {
        // Rule 101.4: each player chooses in turn order, then all of them
        // are sacrificed at once.
        player: PlayerRef::EachPlayer,
        filter,
        count: Amount::Fixed(1),
    };
    CardDefinition::creature(
        GAIUS_VAN_BAELSAR,
        "Gaius van Baelsar",
        "{2}{B}{B}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], each_sacrifices(ObjectFilter::creature().token(true))),
                (vec![], each_sacrifices(ObjectFilter::creature().token(false))),
                (
                    vec![],
                    each_sacrifices(ObjectFilter::permanent().with_type(CardType::Enchantment)),
                ),
            ],
            false,
        )
        .with_text("When Gaius van Baelsar enters, choose one —\n• Each player sacrifices a creature token of their choice.\n• Each player sacrifices a nontoken creature of their choice.\n• Each player sacrifices an enchantment of their choice."),
    )
}
