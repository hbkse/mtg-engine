use crate::helpers::*;
use crate::ids::OTHARRI_SUNS_GLORY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Otharri, Suns' Glory: Flying, lifelink, haste
// Whenever Otharri attacks, you get an experience counter. Then create a 2/2 red Rebel creature token that's tapped and attacking for each experience counter you have.
// {2}{R}{W}, Tap an untapped Rebel you control: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OTHARRI_SUNS_GLORY, "Otharri, Suns' Glory", "{3}{R}{W}", &["Phoenix"], 3, 3)
.legendary()
.with_keywords(&[Keyword::Flying, Keyword::Lifelink, Keyword::Haste])
.with_ability(Ability::triggered(
    Trigger::this_attacks(),
    vec![],
    Effect::seq(vec![
        Effect::player_counters(PlayerRef::Controller, named("experience"), 1),
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("one", token_ids::REBEL),
            Amount::PlayerCounters(PlayerRef::Controller, named("experience")),
        ).tokens_tapped().named("created"),
        Effect::PutIntoCombatAttacking(Objects::named("created")),
    ]),
).with_text("Whenever Otharri attacks, you get an experience counter. Then create a 2/2 red Rebel creature token that's tapped and attacking for each experience counter you have."))
.with_ability(graveyard_ability(
    vec![
        mana("{2}{R}{W}"),
        Cost::tap_matching(ObjectFilter::permanent().subtype("Rebel").you_control().tapped(false), 1),
    ],
    Effect::PutOntoBattlefield {
        what: Objects::This,
        owner_controls: false,
        under: None,
        attached_to: None,
        tapped: true,
        counters: vec![],
    },
    None,
    "{2}{R}{W}, Tap an untapped Rebel you control: Return this card from your graveyard to the battlefield tapped.",
))
}
