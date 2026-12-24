use crate::helpers::*;
use crate::ids::TATSUMASA_THE_DRAGONS_FANG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Tatsumasa, the Dragon's Fang: Equipped creature gets +5/+5.
// {6}, Exile Tatsumasa: Create a 5/5 blue Dragon Spirit creature token with flying. Return Tatsumasa to the battlefield under its owner's control when that token dies.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TATSUMASA_THE_DRAGONS_FANG, "Tatsumasa, the Dragon's Fang", "{6}")
.with_subtypes(&["Equipment"])
.legendary()
.with_ability(Ability::equip("{3}"))
.with_ability(Ability::Static(StaticAbility::ModifyPowerToughness { filter: ObjectFilter::attached(), power: Amount::Fixed(5), toughness: Amount::Fixed(5) }))
.with_ability(Ability::activated(vec![mana("{6}"), Cost::ExileThis], vec![], Effect::seq(vec![
    Effect::create_tokens(CardDefinition::creature_token("Dragon Spirit", &[Color::Blue], &["Dragon", "Spirit"], 5, 5).with_keywords(&[Keyword::Flying]), 1).named("created"),
    // Rule 603.7c: whichever player controls the token when it dies.
    Effect::delayed(DelayedAt::LeavesBattlefield { target: Objects::named("created"), to_graveyard: true, to_exile: false, elsewhere: false },
        Effect::PutOntoBattlefield { what: Objects::This, owner_controls: true, tapped: false, counters: vec![], under: None, attached_to: None }),
])).with_text("{6}, Exile Tatsumasa: Create a 5/5 blue Dragon Spirit creature token with flying. Return Tatsumasa to the battlefield under its owner's control when that token dies."))
}
