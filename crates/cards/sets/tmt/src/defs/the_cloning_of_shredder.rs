use crate::helpers::*;
use crate::ids::THE_CLONING_OF_SHREDDER;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Cloning of Shredder: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Exile target creature card from your graveyard. Create a token that's a copy of it, except it isn't legendary and is a Mutant in addition to its other types.
// II, III — Create a token that's a copy of a card exiled with this Saga, except it isn't legendary and is a Mutant in addition to its other types.
pub fn card() -> CardDefinition {
    let mutant_copy = |of: Objects| Effect::CreateTokenCopies {
        attached_to: None,
        of,
        count: Amount::Fixed(1),
        extra: vec![],
        extra_subtypes: vec![],
        player: None,
        except: CopyExceptions {
            not_legendary: true,
            add_subtypes: vec!["Mutant".into()],
            ..Default::default()
        },
        tapped: false,
    };
    CardDefinition::saga(THE_CLONING_OF_SHREDDER, "The Cloning of Shredder", "{4}{B}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::seq(vec![
                    Effect::ExileWithSource(Objects::Target(0)).named("exiled"),
                    mutant_copy(Objects::named("exiled")),
                ]),
            )
            .with_text("I — Exile target creature card from your graveyard. Create a token that's a copy of it, except it isn't legendary and is a Mutant in addition to its other types."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![],
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_exile().exiled_with_source(),
                        1,
                    ).named("chosen"),
                    mutant_copy(Objects::named("chosen")),
                ]),
            )
            .with_text("II, III — Create a token that's a copy of a card exiled with this Saga, except it isn't legendary and is a Mutant in addition to its other types."),
        )
}
