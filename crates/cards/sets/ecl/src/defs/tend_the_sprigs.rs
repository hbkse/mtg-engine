use crate::helpers::*;
use crate::ids::TEND_THE_SPRIGS;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Tend the Sprigs: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. Then if you control seven or more lands and/or Treefolk, create a 3/4 green Treefolk creature token with reach. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    let lands_and_treefolk = ObjectFilter::permanent().you_control().any_of(vec![
        ObjectFilter::permanent().with_type(CardType::Land),
        ObjectFilter::permanent().subtype("Treefolk"),
    ]);
    CardDefinition::sorcery(TEND_THE_SPRIGS, "Tend the Sprigs", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::basic_land_card_in_library(),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::BattlefieldTapped,
            },
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(lands_and_treefolk),
                    n: 7,
                },
                Effect::create_tokens(token("ecl", token_ids::TREEFOLK_3_4_GREEN), 1),
            ),
        ]),
    )
}
