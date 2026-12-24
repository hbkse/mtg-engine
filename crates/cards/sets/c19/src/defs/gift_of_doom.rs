use crate::ids::GIFT_OF_DOOM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gift of Doom: Enchant creature
// Enchanted creature has deathtouch and indestructible.
// Morph—Sacrifice another creature. (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// As this Aura is turned face up, you may attach it to a creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GIFT_OF_DOOM,
        "Gift of Doom",
        "{4}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::Deathtouch,
    ))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::Indestructible,
    ))
    .with_ability(Ability::morph_with(vec![Cost::sacrifice_permanents(
        ObjectFilter::creature().other(),
        1,
        vec![],
    )]))
    // Rules 708.11 / 701.3a: applied while it's turned face up; only a
    // creature it can enchant may be chosen, without targeting it.
    .with_ability(Ability::as_turned_face_up(Effect::seq(vec![
        Effect::ChooseObjects {
            chooser: PlayerRef::Controller,
            filter: ObjectFilter::creature().attachable_by_all(Objects::This),
            count: Amount::Fixed(1),
            add_to_chosen: false,
            per_type: false,
            up_to: true,
            together: vec![],
        }
        .named("chosen"),
        Effect::Attach {
            what: Objects::This,
            to: Objects::named("chosen"),
        },
    ])))
}
