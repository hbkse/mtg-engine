use crate::helpers::*;
use crate::ids::CALL_OF_THE_DEATH_DWELLER;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Call of the Death-Dweller: Return up to two target creature cards with total mana value 3 or less from your graveyard to the battlefield. Put a deathtouch counter on either of them. Then put a menace counter on either of them.
pub fn card() -> CardDefinition {
    let tracked = || creatures_you_control().among(Objects::named("entered"));
    CardDefinition::sorcery(
        CALL_OF_THE_DEATH_DWELLER,
        "Call of the Death-Dweller",
        "{2}{B}",
    )
    .spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard())
                .up_to(Amount::Fixed(2))
                .together(Together::TotalManaValueAtMost(Amount::Fixed(3))),
        ],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::EachTarget,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            }
            .named("entered"),
            Effect::choose_objects(PlayerRef::Controller, tracked(), 1).named("chosen"),
            put_counters(Objects::named("chosen"), named("deathtouch"), 1),
            Effect::choose_objects(PlayerRef::Controller, tracked(), 1).named("picked"),
            put_counters(Objects::named("picked"), named("menace"), 1),
        ]),
    )
}
