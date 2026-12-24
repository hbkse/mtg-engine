use crate::ids::VADROK_APEX_OF_THUNDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vadrok, Apex of Thunder: Mutate {1}{W/U}{R}{R} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Flying, first strike
// Whenever this creature mutates, you may cast target noncreature card with mana value 3 or less from your graveyard without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VADROK_APEX_OF_THUNDER,
        "Vadrok, Apex of Thunder",
        "{U}{R}{W}",
        &["Elemental", "Dinosaur", "Cat"],
        3,
        3,
    )
    .legendary()
    .mutate("{1}{W/U}{R}{R}")
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .not_type(CardType::Creature)
                    .max_mana_value(3),
            )],
            Effect::may_cast(Objects::Target(0), true),
        )
        .with_text("Whenever this creature mutates, you may cast target noncreature card with mana value 3 or less from your graveyard without paying its mana cost."),
    )
}
