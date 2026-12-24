use crate::helpers::count;
use crate::ids::MARALEN_FAE_ASCENDANT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Maralen, Fae Ascendant: Flying
// Whenever Maralen or another Elf or Faerie you control enters, exile the top two cards of target opponent's library.
// Once each turn, you may cast a spell with mana value less than or equal to the number of Elves and Faeries you control from among cards exiled with Maralen this turn without paying its mana cost.
pub fn card() -> CardDefinition {
    let elves_and_faeries = || {
        ObjectFilter::permanent()
            .subtype("Elf")
            .subtype("Faerie")
            .you_control()
    };
    CardDefinition::creature(
        MARALEN_FAE_ASCENDANT,
        "Maralen, Fae Ascendant",
        "{2}{B}{G}{U}",
        &["Elf", "Faerie", "Noble"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::enters(elves_and_faeries().other()),
            ]),
            vec![TargetSpec::opponent()],
            Effect::ExileWithSource(Objects::TopOfLibrary {
                of: PlayerRef::Target(0),
                count: Box::new(Amount::Fixed(2)),
            }),
        )
        .with_text("Whenever Maralen or another Elf or Faerie you control enters, exile the top two cards of target opponent's library."),
    )
    // Rules 601.2, 118.9: a once-each-turn permission to cast one of the
    // cards exiled with it this turn without paying its mana cost.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_exile()
            .exiled_with_source()
            .entered_zone_this_turn()
            .max_mana_value_amount(count(elves_and_faeries())),
        cast_only: true,
        free: true,
        once_per_type: false,
        condition: Some(Condition::PermissionUnusedThisTurn),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
