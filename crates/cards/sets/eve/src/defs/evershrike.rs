use crate::helpers::*;
use crate::ids::EVERSHRIKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Evershrike: Flying
// This creature gets +2/+2 for each Aura attached to it.
// {X}{W/B}{W/B}: Return this card from your graveyard to the battlefield. You may put an Aura card with mana value X or less from your hand onto the battlefield attached to it. If you don't, exile this creature.
pub fn card() -> CardDefinition {
    // "You may put an Aura ... If you don't": whether one was chosen.
    let has_aura = || Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::named("chosen"),
            what: Aggregate::Count,
        },
        n: 1,
    };
    let per_aura = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent().subtype("Aura").attached_to_this(),
            )),
            2,
        )
    };
    CardDefinition::creature(
        EVERSHRIKE,
        "Evershrike",
        "{3}{W/B}{W/B}",
        &["Elemental", "Spirit"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: per_aura(),
        toughness: per_aura(),
    }))
    .with_ability(graveyard_ability(
        vec![mana("{X}{W/B}{W/B}")],
        Effect::seq(vec![
            // Rule 400.7: it's a new object; what follows reads it by
            // name (this ability's source is the old graveyard card).
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            }.named("entered"),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_hand()
                    .subtype("Aura")
                    .max_mana_value_amount(Amount::X),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }.named("chosen"),
            Effect::when(
                has_aura(),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    under: None,
                    attached_to: Some(Objects::named("entered")),
                    tapped: false,
                    counters: vec![],
                },
            ),
            Effect::when(
                Condition::Not(Box::new(has_aura())),
                Effect::exile(Objects::named("entered")),
            ),
        ]),
        None,
        "{X}{W/B}{W/B}: Return this card from your graveyard to the battlefield. You may put an Aura card with mana value X or less from your hand onto the battlefield attached to it. If you don't, exile this creature.",
    ))
}
