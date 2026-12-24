use crate::ids::CALAMITY_GALLOPING_INFERNO;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Calamity, Galloping Inferno: Haste
// Whenever Calamity attacks while saddled, choose a nonlegendary creature that saddled it this turn and create a tapped and attacking token that's a copy of it. Sacrifice that token at the beginning of the next end step. Repeat this process once.
// Saddle 1
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALAMITY_GALLOPING_INFERNO,
        "Calamity, Galloping Inferno",
        "{4}{R}{R}",
        &["Horse", "Mount"],
        4,
        6,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            // "Repeat this process once": the process runs twice, and the
            // second choice may be the same creature.
            Effect::Repeat {
                times: Amount::Fixed(2),
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::creature()
                            .saddled_source()
                            .not_supertype(Supertype::Legendary),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }.named("chosen"),
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::named("chosen"),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                        tapped: true,
}.named("created"),
                    // Rule 508.4: it enters attacking.
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                    Effect::delayed(DelayedAt::NextEndStep, Effect::sacrifice(Objects::named("created"))),
                ])),
            },
        )
        .with_text("Whenever Calamity attacks while saddled, choose a nonlegendary creature that saddled it this turn and create a tapped and attacking token that's a copy of it. Sacrifice that token at the beginning of the next end step. Repeat this process once."),
    )
    .with_ability(Ability::saddle(1))
}
