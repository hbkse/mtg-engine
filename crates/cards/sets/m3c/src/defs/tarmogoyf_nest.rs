use crate::ids::{TARMOGOYF, TARMOGOYF_NEST};
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Tarmogoyf Nest: Enchant land
// Enchanted land has "{1}{G}, {T}: Create a Tarmogoyf token." (It's a {1}{G} Lhurgoyf creature with "Tarmogoyf's power is equal to the number of card types among cards in all graveyards and its toughness is equal to that number plus 1.")
// Rule 111.11: Tarmogoyf isn't a predefined token, so the token is
// the Tarmogoyf card's characteristics.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TARMOGOYF_NEST,
        "Tarmogoyf Nest",
        "{2}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .also_type(CardType::Kindred)
    .with_subtypes(&["Lhurgoyf", "Aura"])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{1}{G}").unwrap()), Cost::Tap],
                vec![],
                Effect::CreateNamedToken {
                    player: PlayerRef::Controller,
                    card: TARMOGOYF,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{1}{G}, {T}: Create a Tarmogoyf token."),
        ),
    }))
}
