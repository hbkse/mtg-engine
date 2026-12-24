use crate::helpers::*;
use crate::ids::TOME_SHREDDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Tome Shredder: Haste
// {T}, Exile an instant or sorcery card from your graveyard: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOME_SHREDDER, "Tome Shredder", "{2}{R}", &["Wolf"], 2, 2)
        .with_keywords(&[Haste])
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::ExileMatching(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .any_type(&[CardType::Instant, CardType::Sorcery]),
                    ),
                ],
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("{T}, Exile an instant or sorcery card from your graveyard: Put a +1/+1 counter on this creature."),
        )
}
