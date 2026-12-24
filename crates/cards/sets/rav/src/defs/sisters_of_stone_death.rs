use crate::ids::SISTERS_OF_STONE_DEATH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sisters of Stone Death: {G}: Target creature blocks Sisters of Stone Death this turn if able. {B}{G}: Exile target creature blocking or blocked by Sisters of Stone Death. {2}{B}: Put a creature card exiled with Sisters of Stone Death onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SISTERS_OF_STONE_DEATH,
        "Sisters of Stone Death",
        "{4}{B}{B}{G}{G}",
        &["Gorgon"],
        7,
        5,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{G}").unwrap())],
            vec![TargetSpec::creature()],
            Effect::must_block(Objects::Target(0), Objects::This),
        )
        .with_text("{G}: Target creature blocks Sisters of Stone Death this turn if able."),
    )
    .with_ability(
        // Rule 607.2a: linked to the next ability.
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{B}{G}").unwrap())],
            vec![TargetSpec::object(
                ObjectFilter::creature().in_combat_with_source(),
            )],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("{B}{G}: Exile target creature blocking or blocked by Sisters of Stone Death."),
    )
    .with_ability(
        // Rule 607.3: "a creature card": its controller chooses one.
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{2}{B}").unwrap())],
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_exile()
                        .with_type(CardType::Creature)
                        .exiled_with_source(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("{2}{B}: Put a creature card exiled with Sisters of Stone Death onto the battlefield under your control."),
    )
}
