use crate::helpers::*;
use crate::ids::GRIMOIRE_THIEF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grimoire Thief: Whenever this creature becomes tapped, exile the top three cards of target opponent's library face down.
// You may look at cards exiled with this creature.
// {U}, Sacrifice this creature: Turn all cards exiled with this creature face up. Counter all spells with those names.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIMOIRE_THIEF,
        "Grimoire Thief",
        "{U}{U}",
        &["Merfolk", "Rogue"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![TargetSpec::opponent()],
            Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
                of: PlayerRef::Target(0),
                count: Box::new(Amount::Fixed(3)),
            }),
        )
        .with_text("Whenever this creature becomes tapped, exile the top three cards of target opponent's library face down."),
    )
    .with_ability(Ability::Static(StaticAbility::MayLookAt(
        ObjectFilter::card_in_exile().exiled_with_source(),
    )))
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                // Rule 406.3: turned face up in exile; the link to them
                // survives the sacrifice (603.10a looks back).
                Effect::TurnFaceUp(Objects::ExiledWithThis).named("turned"),
                // Rule 201.2: any spell with one of those names, whoever
                // controls it.
                Effect::counter_all(
                    Some(ObjectFilter::spell().shares(
                        SharedQuality::Name,
                        ObjectFilter::in_zone(FilterZone::Exile)
                            .among(Objects::named("turned")),
                    )),
                    None,
                ),
            ]),
        )
        .with_text("{U}, Sacrifice this creature: Turn all cards exiled with this creature face up. Counter all spells with those names."),
    )
}
