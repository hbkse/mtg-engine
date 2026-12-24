use crate::ids::SHIKO_PARAGON_OF_THE_WAY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shiko, Paragon of the Way: Flying, vigilance
// When Shiko enters, exile target nonland card with mana value 3 or less from your graveyard. Copy it, then you may cast the copy without paying its mana cost. (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIKO_PARAGON_OF_THE_WAY,
        "Shiko, Paragon of the Way",
        "{2}{U}{R}{W}",
        &["Spirit", "Dragon"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .not_type(mtg_engine_core::card::CardType::Land)
                    .max_mana_value(3),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::cast_copy_of(Objects::named("exiled"), true),
            ]),
        )
        .with_text("When Shiko enters, exile target nonland card with mana value 3 or less from your graveyard. Copy it, then you may cast the copy without paying its mana cost."),
    )
}
