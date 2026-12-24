use crate::helpers::creatures_you_control;
use crate::ids::MIDNIGHT_CRUSADER_SHUTTLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Midnight Crusader Shuttle: Midnight Entity — Whenever this Vehicle attacks, defending player faces a villainous choice — That player sacrifices a creature of their choice, or you gain control of a creature of your choice that player controls until end of turn. If you gain control of a creature this way, tap it, and it's attacking that player.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIDNIGHT_CRUSADER_SHUTTLE, "Midnight Crusader Shuttle", "{4}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 4)
        .with_ability(
            Ability::when_attacks(Effect::faces_villainous_choice(
                PlayerRef::DefendingPlayer,
                [
                    (
                        "That player sacrifices a creature of their choice",
                        Effect::PlayerSacrifices {
                            player: PlayerRef::ThatPlayer,
                            filter: ObjectFilter::creature(),
                            count: Amount::Fixed(1),
                        },
                    ),
                    (
                        "You gain control of a creature of your choice that player controls until end of turn. If you gain control of a creature this way, tap it, and it's attacking that player",
                        Effect::seq(vec![
                            Effect::ChooseObjects {
                                chooser: PlayerRef::Controller,
                                filter: ObjectFilter::creature().controlled_by_that_player(),
                                count: Amount::Fixed(1),
                                add_to_chosen: false,
                                per_type: false,
                                up_to: false,
                                together: vec![],
                            }
                            .named("chosen"),
                            Effect::GainControl {
                                what: Objects::named("chosen"),
                                player: PlayerRef::Controller,
                                until_end_of_turn: true,
                            },
                            // Not if the effect couldn't give control of it.
                            Effect::call(
                                "gained",
                                Objects::Matching(
                                    creatures_you_control().among(Objects::named("chosen")),
                                ),
                            ),
                            Effect::Tap(Objects::named("gained")),
                            Effect::PutIntoCombatAttackingPlayer {
                                what: Objects::named("gained"),
                                player: PlayerRef::ThatPlayer,
                            },
                        ]),
                    ),
                ],
            ))
            .with_text("Midnight Entity — Whenever this Vehicle attacks, defending player faces a villainous choice — That player sacrifices a creature of their choice, or you gain control of a creature of your choice that player controls until end of turn. If you gain control of a creature this way, tap it, and it's attacking that player."),
        )
        .with_ability(Ability::crew(2))
}
