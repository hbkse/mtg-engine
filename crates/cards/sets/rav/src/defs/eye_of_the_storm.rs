use crate::helpers::*;
use crate::ids::EYE_OF_THE_STORM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Eye of the Storm: Whenever a player casts an instant or sorcery card, exile it. Then that player copies each instant or sorcery card exiled with this enchantment. For each copy, the player may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EYE_OF_THE_STORM, "Eye of the Storm", "{5}{U}{U}")
        .with_ability(
            Ability::triggered(
                // "Card": a copy of a spell doesn't trigger it (ruling).
                Trigger::casts(Who::Any, instant_or_sorcery_spell().represented_by_card()),
                vec![],
                Effect::seq(vec![
                    Effect::ExileWithSource(Objects::Triggering),
                    // Rules 707.12 / 608.2c: that player copies every card
                    // exiled with it (whoever owns them) and casts any of
                    // the copies, in the order they choose.
                    Effect::performed_by(
                        PlayerRef::Triggering,
                        Effect::cast_copies_free(Objects::ExiledWithThis, u32::MAX),
                    ),
                ]),
            )
            .with_text("Whenever a player casts an instant or sorcery card, exile it. Then that player copies each instant or sorcery card exiled with this enchantment. For each copy, the player may cast the copy without paying its mana cost."),
        )
}
