use crate::helpers::*;
use crate::ids::HELLION_CRUCIBLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType::*};
use mtg_engine_core::object::CounterKind;

// Hellion Crucible: {T}: Add {C}.
// {1}{R}, {T}: Put a pressure counter on this land.
// {1}{R}, {T}, Remove two pressure counters from this land and sacrifice it: Create a 4/4 red Hellion creature token with haste. (It can attack and {T} as soon as it comes under your control.)
pub fn card() -> CardDefinition {
    let pressure = || CounterKind::Named("pressure".into());
    // Scryfall's Hellion token has no haste; this one is made as the text
    // describes it (rule 111.4), so it stays inline.
    let hellion = CardDefinition::creature_token("Hellion", &[Color::Red], &["Hellion"], 4, 4)
        .with_keywords(&[Haste]);
    CardDefinition::land(HELLION_CRUCIBLE, "Hellion Crucible")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::Tap],
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: pressure(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{1}{R}, {T}: Put a pressure counter on this land."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{R}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: pressure(),
                        count: 2,
                    },
                    Cost::SacrificeThis,
                ],
                vec![],
                Effect::create_tokens(hellion, 1),
            )
            .with_text("{1}{R}, {T}, Remove two pressure counters from this land and sacrifice it: Create a 4/4 red Hellion creature token with haste."),
        )
}
