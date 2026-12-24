use crate::helpers::*;
use crate::ids::FARID_ENTERPRISING_SALVAGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, SpellMode, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Farid, Enterprising Salvager: Whenever a nontoken artifact you control is put into a graveyard from the battlefield, create a colorless artifact token named Scrap.
// {1}{R}, Sacrifice an artifact: Choose one —
// • Put a +1/+1 counter on Farid. It gains menace until end of turn.
// • Goad target creature.
// • Discard a card, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FARID_ENTERPRISING_SALVAGER, "Farid, Enterprising Salvager", "{2}{R}", &["Human", "Soldier"], 3, 3)
.legendary()
.with_ability(Ability::triggered(
    Trigger::put_into_graveyard_from(
        ObjectFilter::permanent().with_type(CardType::Artifact).you_control().token(false),
        FilterZone::Battlefield,
    ),
    vec![],
    Effect::create_tokens(token("brc", token_ids::SCRAP), 1),
).with_text("Whenever a nontoken artifact you control is put into a graveyard from the battlefield, create a colorless artifact token named Scrap."))
// Rules 700.2 / 700.2a: the mode is chosen as it's activated.
.with_ability(Ability::Activated(ActivatedAbility {
    modes: vec![
        SpellMode::new(vec![], Effect::seq(vec![
            Effect::plus_one_counters_on_self(1),
            Effect::gain_keyword(Objects::This, Keyword::Menace),
        ])),
        SpellMode::new(vec![TargetSpec::creature()], Effect::goad(Objects::Target(0))),
        SpellMode::new(vec![], Effect::seq(vec![discard(1), Effect::draw(1)])),
    ],
    ..ActivatedAbility::new(
        vec![mana("{1}{R}"), Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact).you_control())],
        vec![],
        Effect::seq(vec![]),
    )
}).with_text("{1}{R}, Sacrifice an artifact: Choose one —"))
}
