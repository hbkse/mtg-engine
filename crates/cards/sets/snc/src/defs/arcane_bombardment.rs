use crate::helpers::*;
use crate::ids::ARCANE_BOMBARDMENT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Arcane Bombardment: Whenever you cast your first instant or sorcery spell each turn, exile an instant or sorcery card at random from your graveyard. Then copy each card exiled with this enchantment. You may cast any number of the copies without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ARCANE_BOMBARDMENT, "Arcane Bombardment", "{4}{R}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::You, instant_or_sorcery_spell(), 1),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(instant_or_sorcery_in_your_graveyard()),
                        filter: instant_or_sorcery_in_your_graveyard(),
                        count: 1,
                    }.named("chosen"),
                    Effect::ExileWithSource(Objects::named("chosen")),
                    // Rule 707.12: copy the cards, cast the copies.
                    Effect::cast_copies_free(Objects::ExiledWithThis, u32::MAX),
                ]),
            )
            .with_text("Whenever you cast your first instant or sorcery spell each turn, exile an instant or sorcery card at random from your graveyard. Then copy each card exiled with this enchantment. You may cast any number of the copies without paying their mana costs."),
        )
}
