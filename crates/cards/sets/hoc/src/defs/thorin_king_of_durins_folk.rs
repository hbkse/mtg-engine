use crate::helpers::*;
use crate::ids::THORIN_KING_OF_DURINS_FOLK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Thorin, King of Durin's Folk: Whenever Thorin or another Dwarf you control enters, create a Treasure token.
// Other Dwarves you control get +1/+0 for each artifact token you control.
pub fn card() -> CardDefinition {
    let dwarves = || ObjectFilter::permanent().subtype("Dwarf").you_control();
    CardDefinition::creature(
        THORIN_KING_OF_DURINS_FOLK,
        "Thorin, King of Durin's Folk",
        "{3}{R}{W}",
        &["Dwarf", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent().any_of(vec![ObjectFilter::attached_self(), dwarves()]),
            ),
            vec![],
            Effect::create_tokens(token("hob", token_ids::TREASURE), 1),
        )
        .with_text("Whenever Thorin or another Dwarf you control enters, create a Treasure token."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: dwarves().other(),
        power: count(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .token(true)
                .you_control(),
        ),
        toughness: Amount::Fixed(0),
    }))
}
