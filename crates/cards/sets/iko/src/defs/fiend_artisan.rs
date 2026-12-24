use crate::helpers::*;
use crate::ids::FIEND_ARTISAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fiend Artisan: This creature gets +1/+1 for each creature card in your graveyard.
// {X}{B/G}, {T}, Sacrifice another creature: Search your library for a creature card with mana value X or less, put it onto the battlefield, then shuffle. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIEND_ARTISAN, "Fiend Artisan", "{B/G}{B/G}", &["Nightmare"], 1, 1)
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(creature_card_in_your_graveyard()),
        toughness: count(creature_card_in_your_graveyard()),
    }))
    .with_ability(Ability::activated(
        vec![mana("{X}{B/G}"), Cost::Tap, Cost::SacrificeMatching(ObjectFilter::creature().you_control().other())],
        vec![],
        Effect::search_library(ObjectFilter::card_in_library().with_type(CardType::Creature).max_mana_value_amount(Amount::X), 1, CardDestination::Battlefield),
    )
    .with_text("{X}{B/G}, {T}, Sacrifice another creature: Search your library for a creature card with mana value X or less, put it onto the battlefield, then shuffle. Activate only as a sorcery.")
    .activate_only_as_sorcery())
}
