use crate::helpers::*;
use crate::ids::WINTER_SOLDIER_ICY_ASSASSIN;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Winter Soldier, Icy Assassin: Vigilance, menace
// Winter Soldier gets +2/+0 for each Equipment attached to him.
// {3}{W}{B}: Return this card from your graveyard to the battlefield with a finality counter on him. Then you may attach an Equipment you control to him. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    let equipment = ObjectFilter::permanent().subtype("Equipment");
    CardDefinition::creature(
        WINTER_SOLDIER_ICY_ASSASSIN,
        "Winter Soldier, Icy Assassin",
        "{W}{B}",
        &["Human", "Assassin", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Vigilance, Menace])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::Scaled(Box::new(count(equipment.clone().attached_to_this())), 2),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(graveyard_ability(
        vec![mana("{3}{W}{B}")],
        Effect::seq(vec![
            return_with_finality_counter().named("returned"),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: equipment.you_control(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }.named("chosen"),
            // Rule 701.3a: the chosen Equipment becomes attached to him.
            Effect::Attach {
                what: Objects::named("chosen"),
                to: Objects::named("returned"),
            },
        ]),
        None,
        "{3}{W}{B}: Return this card from your graveyard to the battlefield with a finality counter on him. Then you may attach an Equipment you control to him.",
    ))
}
