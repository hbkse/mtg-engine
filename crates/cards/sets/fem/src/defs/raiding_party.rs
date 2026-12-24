use crate::ids::RAIDING_PARTY;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Raiding Party: This enchantment can't be the target of white spells or abilities from white sources.
// Sacrifice an Orc: Each player may tap any number of untapped white creatures they control. For each creature tapped this way, that player chooses up to two Plains. Then destroy all Plains that weren't chosen this way by any player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RAIDING_PARTY, "Raiding Party", "{2}{R}")
        .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
            filter: ObjectFilter::attached_self(),
            spells: Some(ObjectFilter::spell().color(Color::White)),
            abilities: Some(ObjectFilter::in_zone(FilterZone::Any).color(Color::White)),
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().subtype("Orc").you_control(),
                )],
                vec![],
                Effect::seq(vec![
                    Effect::StartNaming,
                    Effect::Name("kept".into()),
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayer,
                        effect: Box::new(Effect::seq(vec![
                            Effect::choose_any_number(
                                PlayerRef::ThatPlayer,
                                ObjectFilter::creature()
                                    .color(Color::White)
                                    .tapped(false)
                                    .controlled_by_that_player(),
                            )
                            .named("guards"),
                            Effect::Tap(Objects::named("guards")).named("tapped"),
                            Effect::ChooseObjects {
                                chooser: PlayerRef::ThatPlayer,
                                filter: ObjectFilter::permanent().subtype("Plains"),
                                count: Amount::Scaled(Box::new(Amount::named("tapped")), 2),
                                add_to_chosen: false,
                                per_type: false,
                                up_to: true,
                                together: vec![],
                            }
                            .joining("kept"),
                        ])),
                    },
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::permanent()
                            .subtype("Plains")
                            .other_than(Objects::named("kept")),
                    )),
                ]),
            )
            .with_text("Sacrifice an Orc: Each player may tap any number of untapped white creatures they control. For each creature tapped this way, that player chooses up to two Plains. Then destroy all Plains that weren't chosen this way by any player."),
        )
}
