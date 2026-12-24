use crate::helpers::*;
use crate::ids::LEITMOTIF_COMPOSER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Leitmotif Composer: Whenever this creature deals combat damage to a player, draw a card.
// Whenever you cast an instant or sorcery spell with mana value 5 or greater, create a token that's a copy of this creature.
// {2}{U}: Creatures named Leitmotif Composer can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LEITMOTIF_COMPOSER, "Leitmotif Composer", "{2}{U}", &["Human", "Bard"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever this creature deals combat damage to a player, draw a card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(instant_or_sorcery_spell().min_mana_value(5)),
                vec![],
                token_copy(Objects::This, Default::default()),
            )
            .with_text("Whenever you cast an instant or sorcery spell with mana value 5 or greater, create a token that's a copy of this creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}")],
                vec![],
                // Rule 611.2c: it changes no characteristics, so it covers
                // creatures with that name that arrive later this turn.
                Effect::restrict(
                    Objects::Matching(ObjectFilter::creature().named("Leitmotif Composer")),
                    Restriction::CantBeBlocked,
                ),
            )
            .with_text("{2}{U}: Creatures named Leitmotif Composer can't be blocked this turn."),
        )
}
