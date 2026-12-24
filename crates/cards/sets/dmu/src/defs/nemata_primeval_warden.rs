use crate::helpers::*;
use crate::ids::NEMATA_PRIMEVAL_WARDEN;
use crate::token_ids;
use mtg_engine_core::ability::{
    Ability, Cost, Instead, Keyword::Reach, ProposedEvent, StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Nemata, Primeval Warden: Reach
// If a creature an opponent controls would die, exile it instead. When you do, create a 1/1 green Saproling creature token.
// {G}, Sacrifice a Saproling: Nemata gets +2/+2 until end of turn.
// {1}{B}, Sacrifice two Saprolings: Draw a card.
pub fn card() -> CardDefinition {
    let saprolings = || ObjectFilter::permanent().subtype("Saproling").you_control();
    CardDefinition::creature(
        NEMATA_PRIMEVAL_WARDEN,
        "Nemata, Primeval Warden",
        "{2}{B}{G}",
        &["Treefolk"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Reach])
    // Rule 614.1a, then a reflexive triggered ability (603.12) for each
    // creature exiled this way.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: opponents_creature(),
        },
        instead: Instead::ExileWithSource(Some(Box::new(Effect::ReflexiveTrigger {
            targets: vec![],
            effect: Box::new(Effect::create_tokens(token("dmu", token_ids::SAPROLING), 1)),
        }))),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::SacrificeMatching(saprolings())],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("{G}, Sacrifice a Saproling: Nemata gets +2/+2 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::sacrifice_permanents(saprolings(), 2, vec![]),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}{B}, Sacrifice two Saprolings: Draw a card."),
    )
}
