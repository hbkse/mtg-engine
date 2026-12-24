use crate::ids::BILBO_THIEF_IN_THE_NIGHT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bilbo, Thief in the Night: Spells you cast from anywhere other than your hand cost {1} less to cast.
// Whenever Bilbo attacks, you may cast an artifact, instant, or sorcery spell from your graveyard. If an instant or sorcery spell cast this way would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    let cast = |exiled_instead_of_graveyard| Effect::CastIfAble {
        less: 0,
        any_mana: false,
        transformed: false,
        face_down: false,
        spell_max_mana_value: None,
        spells: None,
        what: Objects::named("chosen"),
        player: PlayerRef::Controller,
        free: false,
        optional: true,
        exiled_instead_of_graveyard,
        cost: None,
    };
    CardDefinition::creature(
        BILBO_THIEF_IN_THE_NIGHT,
        "Bilbo, Thief in the Night",
        "{1}{U}",
        &["Halfling", "Rogue"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::in_zone(FilterZone::Any).not_cast_from_hand(),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard()
                        .you_own()
                        .any_type(&[Artifact, Instant, Sorcery]),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::named("chosen"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).any_type(&[Instant, Sorcery]),
                    },
                    cast(true),
                    cast(false),
                ),
            ]),
        )
        .with_text("Whenever Bilbo attacks, you may cast an artifact, instant, or sorcery spell from your graveyard. If an instant or sorcery spell cast this way would be put into your graveyard, exile it instead."),
    )
}
