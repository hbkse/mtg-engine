use crate::helpers::*;
use crate::ids::RENEGADE_BULL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Renegade Bull: Trample
// Whenever you cast an instant or sorcery spell, this creature gets +X/+0 until end of turn, where X is that spell's mana value.
// Whenever this creature attacks, exile up to one target instant or sorcery card from your graveyard and copy it. You may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RENEGADE_BULL, "Renegade Bull", "{4}{R}", &["Ox"], 0, 5)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: that_spells_mana_value(),
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("Whenever you cast an instant or sorcery spell, this creature gets +X/+0 until end of turn, where X is that spell's mana value."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard()).optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::cast_copy_of(Objects::named("exiled"), true),
                ]),
            )
            .with_text("Whenever this creature attacks, exile up to one target instant or sorcery card from your graveyard and copy it. You may cast the copy without paying its mana cost."),
        )
}
